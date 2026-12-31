import React, { useEffect, useState } from "react";
import { RubberBandScroll, SplitPaneLayout, StyledFilePicker, WheelSafeNumberInput } from "@dontkwo/astryx-ui";
import {
  cfdBuildGeometry,
  cfdEvaluateCondition,
  cfdExportCase,
  cfdGenerateTaccScript,
  cfdGetDefaults,
  cfdGetValidation,
  cfdImportCad,
  cfdImportOrk,
  cfdLoadSample,
  cfdProbeDesktopEnv,
} from "../api/rocketClient";
import { s } from "../styles";
import type {
  CfdConditionResponse,
  CfdExportResponse,
  CfdGeometryResponse,
  CfdSampleResponse,
  CfdSampleSummary,
  CfdValidationResponse,
  GeometryParams,
  MeshPreset,
  NoseconeShape,
  OpenFoamDialect,
  SurfaceShadingMode,
  TurbulenceModel,
} from "../types/cfd";
import { SvgChart } from "../components/common/SvgChart";
import { Viewport3D } from "../components/visualizers/Viewport3D";

interface AeroCfdViewProps {
  theme: "dark" | "light";
  externalGeometry: GeometryParams | null;
  onImportFromSizer: () => void;
}

type CfdSubTab = "viewport" | "views2d" | "envelope" | "residuals" | "export";

const DEFAULT_GEOM: GeometryParams = {
  noseconeShape: "ogive",
  noseconeLength: 0.45,
  bodyLength: 1.55,
  diameter: 0.15,
  finCount: 4,
  finSpan: 0.14,
  finRootChord: 0.24,
  finTipChord: 0.11,
  finSweep: 0.09,
  finThickness: 0.008,
  boattailEnabled: true,
  boattailLength: 0.14,
  boattailAftDiameter: 0.108,
};

function bytesToBase64(bytes: Uint8Array): string {
  let binary = "";
  for (let i = 0; i < bytes.length; i += 1) {
    binary += String.fromCharCode(bytes[i]);
  }
  return btoa(binary);
}

export function AeroCfdView({ theme, externalGeometry, onImportFromSizer }: AeroCfdViewProps): React.ReactElement {
  const [geom, setGeom] = useState<GeometryParams>(DEFAULT_GEOM);
  const [altitudeM, setAltitudeM] = useState(1500);
  const [velocityMps, setVelocityMps] = useState(420);
  const [alphaDeg, setAlphaDeg] = useState(2.5);
  const [meshPreset, setMeshPreset] = useState<MeshPreset>("Medium");
  const [turbulence, setTurbulence] = useState<TurbulenceModel>("kOmegaSST");
  const [dialect, setDialect] = useState<OpenFoamDialect>("esi");
  const [shading, setShading] = useState<SurfaceShadingMode>("cp");
  const [subTab, setSubTab] = useState<CfdSubTab>("viewport");
  const [resetNonce, setResetNonce] = useState(0);

  const [geomResp, setGeomResp] = useState<CfdGeometryResponse | null>(null);
  const [condResp, setCondResp] = useState<CfdConditionResponse | null>(null);
  const [samples, setSamples] = useState<CfdSampleSummary[]>([]);
  const [selectedSample, setSelectedSample] = useState("subsonic_simplefoam");
  const [sampleResp, setSampleResp] = useState<CfdSampleResponse | null>(null);
  const [valResp, setValResp] = useState<CfdValidationResponse | null>(null);
  const [exportResp, setExportResp] = useState<CfdExportResponse | null>(null);
  const [taccHost, setTaccHost] = useState("ls6.tacc.utexas.edu");
  const [taccAlloc, setTaccAlloc] = useState("TG-AST0001");
  const [taccScript, setTaccScript] = useState("");
  const [desktopProbe, setDesktopProbe] = useState<{ wslDistros: string[]; openfoamBashrc: string | null; dockerAvailable: boolean } | null>(null);
  const [errorMsg, setErrorMsg] = useState<string | null>(null);

  const handleSaveCfdJson = (): void => {
    const payload = {
      schema: "rocketautodesigner.cfd.v1",
      geom,
      altitudeM,
      velocityMps,
      alphaDeg,
      meshPreset,
      turbulence,
      dialect,
    };
    const blob = new Blob([JSON.stringify(payload, null, 2)], { type: "application/json" });
    const url = URL.createObjectURL(blob);
    const a = document.createElement("a");
    a.href = url;
    a.download = `cfd_${geom.noseconeShape}_M${(condResp?.condition.mach ?? 1).toFixed(2)}.json`;
    a.click();
    URL.revokeObjectURL(url);
  };

  const handleLoadCfdJson = async (file: File): Promise<void> => {
    try {
      const parsed = JSON.parse(await file.text()) as {
        geom?: GeometryParams;
        altitudeM?: number;
        velocityMps?: number;
        alphaDeg?: number;
        meshPreset?: MeshPreset;
        turbulence?: TurbulenceModel;
        dialect?: OpenFoamDialect;
      };
      if (parsed.geom) setGeom(parsed.geom);
      if (typeof parsed.altitudeM === "number") setAltitudeM(parsed.altitudeM);
      if (typeof parsed.velocityMps === "number") setVelocityMps(parsed.velocityMps);
      if (typeof parsed.alphaDeg === "number") setAlphaDeg(parsed.alphaDeg);
      if (parsed.meshPreset) setMeshPreset(parsed.meshPreset);
      if (parsed.turbulence) setTurbulence(parsed.turbulence);
      if (parsed.dialect) setDialect(parsed.dialect);
      setErrorMsg(null);
    } catch (err) {
      setErrorMsg(err instanceof Error ? err.message : "Failed reading CFD setup JSON.");
    }
  };

  useEffect(() => {
    void cfdGetDefaults()
      .then((def) => {
        setSamples(def.samples);
      })
      .catch(() => undefined);
    void cfdProbeDesktopEnv().then(setDesktopProbe);
    void cfdGetValidation(1.8, 1.5e6).then(setValResp).catch(() => undefined);
  }, []);

  useEffect(() => {
    if (externalGeometry) {
      setGeom(externalGeometry);
    }
  }, [externalGeometry]);

  const rebuildAll = async (nextGeom: GeometryParams): Promise<void> => {
    setErrorMsg(null);
    try {
      const [gRes, cRes] = await Promise.all([
        cfdBuildGeometry(nextGeom, theme),
        cfdEvaluateCondition(nextGeom, altitudeM, velocityMps, alphaDeg, 0, meshPreset),
      ]);
      setGeomResp(gRes);
      setCondResp(cRes);
    } catch (err) {
      setErrorMsg(err instanceof Error ? err.message : "CFD geometry evaluation failed.");
    }
  };

  useEffect(() => {
    void rebuildAll(geom);
  }, [geom, altitudeM, velocityMps, alphaDeg, meshPreset, theme]);

  const handleFileUpload = async (file: File): Promise<void> => {
    setErrorMsg(null);
    try {
      const buf = new Uint8Array(await file.arrayBuffer());
      const b64 = bytesToBase64(buf);
      if (file.name.toLowerCase().endsWith(".ork") || file.name.toLowerCase().endsWith(".xml")) {
        const res = await cfdImportOrk(file.name, b64, theme);
        setGeomResp(res);
        if (res.orkParams) setGeom(res.orkParams);
      } else {
        const res = await cfdImportCad(file.name, b64, 1.0, theme);
        setGeomResp(res);
      }
    } catch (err) {
      setErrorMsg(err instanceof Error ? err.message : "Failed importing CAD/OpenRocket file.");
    }
  };

  const handleLoadSample = async (sid: string): Promise<void> => {
    setSelectedSample(sid);
    setErrorMsg(null);
    try {
      const res = await cfdLoadSample(sid, geom);
      setSampleResp(res);
      setSubTab("residuals");
    } catch (err) {
      setErrorMsg(err instanceof Error ? err.message : "Failed loading sample fixture.");
    }
  };

  const handleExportZip = async (): Promise<void> => {
    setErrorMsg(null);
    try {
      const res = await cfdExportCase(geom, altitudeM, velocityMps, alphaDeg, meshPreset, turbulence, dialect);
      setExportResp(res);
      const binStr = atob(res.zipBase64);
      const bytes = new Uint8Array(binStr.length);
      for (let i = 0; i < binStr.length; i += 1) bytes[i] = binStr.charCodeAt(i);
      const blob = new Blob([bytes], { type: "application/zip" });
      const url = URL.createObjectURL(blob);
      const anchor = document.createElement("a");
      anchor.href = url;
      anchor.download = res.zipFilename;
      anchor.click();
      URL.revokeObjectURL(url);
    } catch (err) {
      setErrorMsg(err instanceof Error ? err.message : "OpenFOAM bundle export failed.");
    }
  };

  const handleGenerateTacc = async (): Promise<void> => {
    try {
      const res = await cfdGenerateTaccScript(
        taccHost,
        taccAlloc,
        2,
        56,
        "02:00:00",
        condResp?.condition.solver ?? "rhoCentralFoam"
      );
      setTaccScript(res.script);
    } catch (err) {
      setErrorMsg(err instanceof Error ? err.message : "SLURM script generation failed.");
    }
  };

  const activeMesh = subTab === "residuals" && sampleResp ? sampleResp.mesh3d : geomResp?.mesh3d ?? null;

  const leftControls = (
    <div style={s.pageStack}>
      <div style={s.card}>
        <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center", gap: "0.5rem", marginBottom: "0.75rem" }}>
          <h2 style={s.sectionTitle}>Airframe Geometry</h2>
          <button id="cfd.import_sizer" type="button" style={s.secondaryBtn} onClick={onImportFromSizer}>
            From Vehicle Studio
          </button>
        </div>

        <div style={s.formGrid}>
          <div style={s.fieldWrap}>
            <label htmlFor="cfd.nosecone" style={s.fieldLabel}>Nosecone Profile</label>
            <select
              id="cfd.nosecone"
              style={s.input}
              value={geom.noseconeShape}
              onChange={(e) => setGeom({ ...geom, noseconeShape: e.target.value as NoseconeShape })}
            >
              <option value="ogive">Tangent Ogive</option>
              <option value="conic">Conic</option>
              <option value="von_karman">Von Karman</option>
              <option value="lv_haack">LV-Haack</option>
            </select>
          </div>
          <div style={s.fieldWrap}>
            <label htmlFor="cfd.nose_len" style={s.fieldLabel}>Nose (m)</label>
            <WheelSafeNumberInput
              id="cfd.nose_len"
              ariaLabel="Nose Length Meters"
              step={0.05}
              value={geom.noseconeLength}
              min={0.05}
              onChange={(val: number) => setGeom({ ...geom, noseconeLength: val })}
            />
          </div>
          <div style={s.fieldWrap}>
            <label htmlFor="cfd.body_len" style={s.fieldLabel}>Body (m)</label>
            <WheelSafeNumberInput
              id="cfd.body_len"
              ariaLabel="Body Length Meters"
              step={0.1}
              value={geom.bodyLength}
              min={0.05}
              onChange={(val: number) => setGeom({ ...geom, bodyLength: val })}
            />
          </div>
          <div style={s.fieldWrap}>
            <label htmlFor="cfd.dia" style={s.fieldLabel}>Diameter (m)</label>
            <WheelSafeNumberInput
              id="cfd.dia"
              ariaLabel="Diameter Meters"
              step={0.01}
              value={geom.diameter}
              min={0.02}
              onChange={(val: number) => setGeom({ ...geom, diameter: val })}
            />
          </div>
          <div style={s.fieldWrap}>
            <label htmlFor="cfd.fin_cnt" style={s.fieldLabel}>Fins (3..8)</label>
            <WheelSafeNumberInput
              id="cfd.fin_cnt"
              ariaLabel="Fin Count"
              value={geom.finCount}
              min={3}
              max={8}
              onChange={(val: number) => setGeom({ ...geom, finCount: Math.max(3, Math.min(8, Math.round(val))) })}
            />
          </div>
          <div style={s.fieldWrap}>
            <label htmlFor="cfd.fin_span" style={s.fieldLabel}>Fin Span (m)</label>
            <WheelSafeNumberInput
              id="cfd.fin_span"
              ariaLabel="Fin Span Meters"
              step={0.01}
              value={geom.finSpan}
              min={0.02}
              onChange={(val: number) => setGeom({ ...geom, finSpan: val })}
            />
          </div>
        </div>

        <details style={{ ...s.subCard, marginTop: "0.75rem" }}>
          <summary style={{ cursor: "pointer", fontWeight: 600, fontSize: "0.875rem" }}>
            Advanced Fin &amp; Boattail Geometry
          </summary>
          <div style={{ ...s.formGrid, marginTop: "0.6rem" }}>
            <div style={s.fieldWrap}>
              <label htmlFor="cfd.fin_root" style={s.fieldLabel}>Fin Root Chord (m)</label>
              <WheelSafeNumberInput id="cfd.fin_root" ariaLabel="Fin Root Chord Meters" step={0.01} value={geom.finRootChord} min={0.02} onChange={(val: number) => setGeom({ ...geom, finRootChord: val })} />
            </div>
            <div style={s.fieldWrap}>
              <label htmlFor="cfd.fin_tip" style={s.fieldLabel}>Fin Tip Chord (m)</label>
              <WheelSafeNumberInput id="cfd.fin_tip" ariaLabel="Fin Tip Chord Meters" step={0.01} value={geom.finTipChord} min={0.01} onChange={(val: number) => setGeom({ ...geom, finTipChord: val })} />
            </div>
            <div style={s.fieldWrap}>
              <label htmlFor="cfd.fin_sweep" style={s.fieldLabel}>Fin Sweep (m)</label>
              <WheelSafeNumberInput id="cfd.fin_sweep" ariaLabel="Fin Sweep Meters" step={0.01} value={geom.finSweep} min={0} onChange={(val: number) => setGeom({ ...geom, finSweep: val })} />
            </div>
            <div style={s.fieldWrap}>
              <label htmlFor="cfd.fin_thick" style={s.fieldLabel}>Fin Thickness (m)</label>
              <WheelSafeNumberInput id="cfd.fin_thick" ariaLabel="Fin Thickness Meters" step={0.001} value={geom.finThickness} min={0.001} onChange={(val: number) => setGeom({ ...geom, finThickness: val })} />
            </div>
            <div style={s.fieldWrap}>
              <label style={s.optionRow}>
                <input id="cfd.boattail_en" type="checkbox" checked={geom.boattailEnabled} onChange={(e) => setGeom({ ...geom, boattailEnabled: e.target.checked })} />
                <span>Enable Boattail</span>
              </label>
            </div>
            {geom.boattailEnabled && (
              <>
                <div style={s.fieldWrap}>
                  <label htmlFor="cfd.bt_len" style={s.fieldLabel}>Boattail Length (m)</label>
                  <WheelSafeNumberInput id="cfd.bt_len" ariaLabel="Boattail Length Meters" step={0.01} value={geom.boattailLength} min={0.02} onChange={(val: number) => setGeom({ ...geom, boattailLength: val })} />
                </div>
                <div style={s.fieldWrap}>
                  <label htmlFor="cfd.bt_aft" style={s.fieldLabel}>Boattail Aft Dia (m)</label>
                  <WheelSafeNumberInput id="cfd.bt_aft" ariaLabel="Boattail Aft Diameter Meters" step={0.01} value={geom.boattailAftDiameter} min={0.02} onChange={(val: number) => setGeom({ ...geom, boattailAftDiameter: val })} />
                </div>
              </>
            )}
          </div>
        </details>

        <div style={{ display: "flex", gap: "0.5rem", marginTop: "0.75rem", flexWrap: "wrap", alignItems: "center" }}>
          <button id="cfd.save_json" type="button" style={s.secondaryBtn} onClick={handleSaveCfdJson}>
            Save CFD JSON
          </button>
          <StyledFilePicker
            label="Open CFD JSON"
            accept=".json,application/json"
            onSelectFile={(file: File) => {
              void handleLoadCfdJson(file);
            }}
          />
        </div>

        <div style={{ marginTop: "0.75rem" }}>
          <StyledFilePicker
            label="Import CAD (.stl/.obj/.ply) or OpenRocket (.ork)"
            accept=".stl,.obj,.ply,.ork,.xml"
            onSelectFile={(file: File) => {
              void handleFileUpload(file);
            }}
          />
        </div>
      </div>

      <div style={s.card}>
        <h2 style={{ ...s.sectionTitle, marginBottom: "0.75rem" }}>Flight &amp; OpenFOAM Setup</h2>
        <div style={s.formGrid}>
          <div style={s.fieldWrap}>
            <label htmlFor="cfd.alt" style={s.fieldLabel}>Altitude (m)</label>
            <WheelSafeNumberInput id="cfd.alt" ariaLabel="Altitude Meters" step={100} value={altitudeM} min={0} max={80000} onChange={setAltitudeM} />
          </div>
          <div style={s.fieldWrap}>
            <label htmlFor="cfd.vel" style={s.fieldLabel}>Velocity (m/s)</label>
            <WheelSafeNumberInput id="cfd.vel" ariaLabel="Velocity Meters per Second" step={10} value={velocityMps} min={5} max={2500} onChange={setVelocityMps} />
          </div>
          <div style={s.fieldWrap}>
            <label htmlFor="cfd.alpha" style={s.fieldLabel}>Alpha (deg)</label>
            <WheelSafeNumberInput id="cfd.alpha" ariaLabel="Angle of Attack Degrees" step={0.5} value={alphaDeg} min={-25} max={25} onChange={setAlphaDeg} />
          </div>
          <div style={s.fieldWrap}>
            <label htmlFor="cfd.mesh" style={s.fieldLabel}>Mesh Preset</label>
            <select id="cfd.mesh" style={s.input} value={meshPreset} onChange={(e) => setMeshPreset(e.target.value as MeshPreset)}>
              <option value="Coarse">Coarse (y+ 30)</option>
              <option value="Medium">Medium (y+ 1)</option>
              <option value="Fine">Fine (y+ 0.5)</option>
            </select>
          </div>
          <div style={s.fieldWrap}>
            <label htmlFor="cfd.dialect" style={s.fieldLabel}>Dialect</label>
            <select id="cfd.dialect" style={s.input} value={dialect} onChange={(e) => setDialect(e.target.value as OpenFoamDialect)}>
              <option value="esi">ESI v2412</option>
              <option value="foundation">Foundation v12</option>
            </select>
          </div>
          <div style={s.fieldWrap}>
            <label htmlFor="cfd.turb" style={s.fieldLabel}>Turbulence</label>
            <select id="cfd.turb" style={s.input} value={turbulence} onChange={(e) => setTurbulence(e.target.value as TurbulenceModel)}>
              <option value="kOmegaSST">kOmegaSST</option>
              <option value="SpalartAllmaras">SpalartAllmaras</option>
            </select>
          </div>
        </div>
        <div style={{ marginTop: "0.75rem" }}>
          <button id="cfd.export_zip" type="button" style={{ ...s.primaryBtn, width: "100%" }} onClick={() => void handleExportZip()}>
            Download OpenFOAM Case (.zip)
          </button>
        </div>
      </div>
    </div>
  );

  const rightWorkspace = (
    <div style={s.pageStack}>
      {errorMsg && (
        <div style={{ ...s.card, borderColor: "var(--ui-danger)", color: "var(--ui-danger)" }}>
          {errorMsg}
        </div>
      )}

      <div style={s.kpiRow}>
        <div style={s.kpiTile}>
          <div style={s.kpiLabel}>Flight Mach</div>
          <div style={s.kpiVal}>{condResp ? condResp.condition.mach.toFixed(4) : "--"}</div>
        </div>
        <div style={s.kpiTile}>
          <div style={s.kpiLabel}>Selected Solver</div>
          <div style={s.kpiVal}>{condResp?.condition.solver ?? "--"}</div>
        </div>
        <div style={s.kpiTile}>
          <div style={s.kpiLabel}>Surface Panels</div>
          <div style={s.kpiVal}>{geomResp ? geomResp.metrics.panelCount.toLocaleString() : "--"}</div>
        </div>
        <div style={s.kpiTile}>
          <div style={s.kpiLabel}>Barrowman Xcp | Cd</div>
          <div style={s.kpiVal}>
            {condResp ? `${condResp.analytical.xcpCalibers.toFixed(2)} cal | ${condResp.analytical.cd.toFixed(4)}` : "--"}
          </div>
        </div>
      </div>

      <div style={s.navGroup}>
        {(
          [
            { id: "viewport", label: "3D Viewport" },
            { id: "views2d", label: "2D Orthographic" },
            { id: "envelope", label: "Solver Envelope" },
            { id: "residuals", label: "Residuals & Samples" },
            { id: "export", label: "Validation & HPC" },
          ] as const
        ).map((tab) => (
          <button
            key={tab.id}
            id={`cfd.subtab_${tab.id}`}
            data-testid="cfd.subtab"
            type="button"
            style={subTab === tab.id ? s.tabBtnActive : s.tabBtn}
            onClick={() => setSubTab(tab.id)}
          >
            {tab.label}
          </button>
        ))}
      </div>

      {subTab === "viewport" && (
        <div style={s.card}>
          <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center", gap: "0.75rem", flexWrap: "wrap", marginBottom: "0.65rem" }}>
            <div style={{ display: "flex", alignItems: "center", gap: "0.5rem" }}>
              <label htmlFor="cfd.shading" style={s.fieldLabel}>Surface Shading</label>
              <select
                id="cfd.shading"
                style={{ ...s.input, width: "auto" }}
                value={shading}
                onChange={(e) => setShading(e.target.value as SurfaceShadingMode)}
              >
                <option value="cp">Modified-Newtonian Cp</option>
                <option value="axial">Axial Station</option>
                <option value="wireframe">Mesh Wireframe</option>
              </select>
            </div>
            <button id="cfd.reset_camera" type="button" style={s.secondaryBtn} onClick={() => setResetNonce((n) => n + 1)}>
              Reset Camera
            </button>
          </div>
          <Viewport3D mesh={activeMesh} shading={shading} theme={theme} resetNonce={resetNonce} />
          {geomResp && (
            <div style={{ ...s.mutedText, marginTop: "0.5rem" }}>
              Length: {geomResp.metrics.lengthMeters.toFixed(3)} m | Wetted Area: {geomResp.metrics.wettedAreaM2.toFixed(3)} m^2 | Frontal Area: {geomResp.metrics.frontalAreaM2.toFixed(4)} m^2
            </div>
          )}
        </div>
      )}

      {subTab === "views2d" && geomResp && (
        <div style={s.card}>
          <h3 style={{ ...s.sectionTitle, marginBottom: "0.65rem" }}>2D Orthographic Profile &amp; Cross-Section</h3>
          <img
            src={`data:image/svg+xml;charset=utf-8,${encodeURIComponent(geomResp.previewSvg)}`}
            alt="2D orthographic rocket engineering schematic"
            style={{ width: "100%", height: "auto", borderRadius: "var(--ui-radius)" }}
          />
        </div>
      )}

      {subTab === "envelope" && condResp && (
        <div style={s.pageStack}>
          <div style={s.card}>
            <SvgChart
              title={`Flight Envelope: ${condResp.condition.physics}`}
              xLabel="Altitude (km)"
              yLabel="Mach Number"
              series={[
                {
                  name: "Mach vs Altitude",
                  points: condResp.envelopeCurve.map((pt) => ({ x: pt.altitudeKm, y: pt.mach })),
                },
              ]}
              theme={theme}
            />
          </div>
          <div style={s.card}>
            <h3 style={{ ...s.sectionTitle, marginBottom: "0.5rem" }}>Barrowman Stability &amp; DATCOM Drag Buildup</h3>
            <div style={s.kpiRow}>
              <div style={s.subCard}>
                <div style={s.kpiLabel}>CN_alpha (total)</div>
                <strong>{condResp.analytical.cnAlphaPerRad.toFixed(3)} / rad</strong>
              </div>
              <div style={s.subCard}>
                <div style={s.kpiLabel}>Zero-Lift Drag Cd0</div>
                <strong>{condResp.analytical.cd0.toFixed(5)}</strong>
              </div>
              <div style={s.subCard}>
                <div style={s.kpiLabel}>Xcp From Nose Tip</div>
                <strong>{condResp.analytical.xcpMeters.toFixed(4)} m ({condResp.analytical.xcpCalibers.toFixed(2)} cal)</strong>
              </div>
              <div style={s.subCard}>
                <div style={s.kpiLabel}>First Prism Layer (y+)</div>
                <strong>{condResp.condition.firstLayerMeters.toExponential(2)} m</strong>
              </div>
            </div>
            <p style={{ ...s.mutedText, marginTop: "0.6rem" }}>{condResp.analytical.envelope.caution}</p>
          </div>
        </div>
      )}

      {subTab === "residuals" && (
        <div style={s.pageStack}>
          <div style={s.card}>
            <div style={{ display: "flex", gap: "0.6rem", flexWrap: "wrap", alignItems: "center" }}>
              <select
                id="cfd.sample_select"
                aria-label="OpenFOAM sample fixture"
                style={{ ...s.input, maxWidth: "24rem" }}
                value={selectedSample}
                onChange={(e) => setSelectedSample(e.target.value)}
              >
                {samples.map((item) => (
                  <option key={item.id} value={item.id}>
                    {item.label}
                  </option>
                ))}
              </select>
              <button
                id="cfd.load_sample"
                data-testid="cfd.load_sample"
                type="button"
                style={s.primaryBtn}
                onClick={() => void handleLoadSample(selectedSample)}
              >
                Load OpenFOAM Sample
              </button>
            </div>
          </div>

          {sampleResp && (
            <>
              <div style={s.card}>
                <SvgChart
                  title={`${sampleResp.caseSummary.solver} Real Solver Residuals (${sampleResp.caseSummary.meshCells.toLocaleString()} cells)`}
                  xLabel="Iteration / Time"
                  yLabel="Initial Residual (log10)"
                  logY
                  series={sampleResp.caseSummary.residuals.map((ser) => ({
                    name: ser.field,
                    points: ser.times.map((t, i) => ({ x: t, y: ser.values[i] })),
                  }))}
                  theme={theme}
                />
              </div>

              <div style={s.card}>
                <h3 style={{ ...s.sectionTitle, marginBottom: "0.65rem" }}>CFD vs. Barrowman/DATCOM Comparison</h3>
                <div className="ui-rubber-scroll" style={s.scrollBoxShort}>
                  <RubberBandScroll>
                    <table style={s.table}>
                    <thead>
                      <tr>
                        <th style={s.th}>Case</th>
                        <th style={s.th}>Solver</th>
                        <th style={s.th}>CFD Cd</th>
                        <th style={s.th}>Analytical Cd</th>
                        <th style={s.th}>Delta %</th>
                        <th style={s.th}>Band</th>
                        <th style={s.th}>Status</th>
                      </tr>
                    </thead>
                    <tbody>
                      {sampleResp.caseSummary.analyticalComparison.map((row) => (
                        <tr key={row.caseName}>
                          <td style={s.td}>{row.caseName}</td>
                          <td style={s.td}>{row.solver}</td>
                          <td style={s.td}>{row.cfdCd.toFixed(4)}</td>
                          <td style={s.td}>{row.analyticalCd.toFixed(4)}</td>
                          <td style={s.td}>{row.cdDeltaPct.toFixed(2)}%</td>
                          <td style={s.td}>{row.envelopeBand}</td>
                          <td style={s.td}>
                            <span style={row.badge === "PASS" ? s.badgePass : s.badgeWarn}>{row.badge}</span>
                          </td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                  </RubberBandScroll>
                </div>
              </div>
            </>
          )}
        </div>
      )}

      {subTab === "export" && (
        <div style={s.pageStack}>
          {valResp && (
            <div style={s.card}>
              <h3 style={{ ...s.sectionTitle, marginBottom: "0.65rem" }}>Canonical Aerodynamic Validation Benchmarks</h3>
              <div className="ui-rubber-scroll" style={s.scrollBoxShort}>
                <RubberBandScroll>
                  <table style={s.table}>
                  <thead>
                    <tr>
                      <th style={s.th}>Benchmark</th>
                      <th style={s.th}>Metric</th>
                      <th style={s.th}>Reference</th>
                    </tr>
                  </thead>
                  <tbody>
                    {valResp.rows.map((row) => (
                      <tr key={row.benchmark}>
                        <td style={s.td}>{row.benchmark}</td>
                        <td style={s.td}>{row.metric}</td>
                        <td style={s.td}>{row.referenceValue}</td>
                      </tr>
                    ))}
                  </tbody>
                </table>
                </RubberBandScroll>
              </div>
            </div>
          )}

          {desktopProbe && (
            <div style={s.card}>
              <h3 style={{ ...s.sectionTitle, marginBottom: "0.5rem" }}>Local Desktop Runner Environment</h3>
              <div style={s.mutedText}>
                WSL2 Distros: {desktopProbe.wslDistros.length > 0 ? desktopProbe.wslDistros.join(", ") : "None detected"} | Docker: {desktopProbe.dockerAvailable ? "Available" : "Not detected"} | OpenFOAM: {desktopProbe.openfoamBashrc ?? "Container / WSL"}
              </div>
            </div>
          )}

          {exportResp && (
            <div style={s.card}>
              <h3 style={{ ...s.sectionTitle, marginBottom: "0.4rem" }}>{exportResp.message}</h3>
              <div style={s.mutedText}>{exportResp.files.join(", ")}</div>
            </div>
          )}

          <div style={s.card}>
            <h3 style={{ ...s.sectionTitle, marginBottom: "0.65rem" }}>TACC HPC SLURM Batch Generator</h3>
            <div style={{ display: "flex", gap: "0.6rem", flexWrap: "wrap", alignItems: "flex-end", marginBottom: "0.65rem" }}>
              <div style={s.fieldWrap}>
                <label htmlFor="cfd.tacc_host" style={s.fieldLabel}>Cluster Login Host</label>
                <input id="cfd.tacc_host" style={s.input} value={taccHost} onChange={(e) => setTaccHost(e.target.value)} />
              </div>
              <div style={s.fieldWrap}>
                <label htmlFor="cfd.tacc_alloc" style={s.fieldLabel}>Allocation ID</label>
                <input id="cfd.tacc_alloc" style={s.input} value={taccAlloc} onChange={(e) => setTaccAlloc(e.target.value)} />
              </div>
              <button id="cfd.gen_tacc" type="button" style={s.secondaryBtn} onClick={() => void handleGenerateTacc()}>
                Generate SLURM Script
              </button>
            </div>
            {taccScript && (
              <pre className="ui-rubber-scroll" style={{ ...s.subCard, fontSize: "0.8rem", margin: 0 }}>{taccScript}</pre>
            )}
          </div>
        </div>
      )}
    </div>
  );

  return <SplitPaneLayout primary={leftControls} secondary={rightWorkspace} />;
}

import React from "react";
import { MaskRevealDialog, RubberBandScroll } from "@dontkwo/astryx-ui";
import { ORBIT_REGIME_GUIDE } from "../../config/formatters";
import { s } from "../../styles";
import type { InspectorTarget } from "../../types/provenance";

interface OrbitGuideModalProps {
  open: boolean;
  onClose: () => void;
  onSelectRegime: (perigeeKm: number, apogeeKm: number, ecc: number, incDeg: number) => void;
}

export function OrbitGuideModal({ open, onClose, onSelectRegime }: OrbitGuideModalProps): React.ReactElement | null {
  if (!open) return null;
  return (
    <MaskRevealDialog open={open} onClose={onClose} title="Reference Orbit Regimes">
      <div style={s.pageStack}>
        <p style={s.mutedText}>Select any orbital profile to populate target apogee, perigee, eccentricity, and inclination.</p>
        <div className="ui-rubber-scroll" style={s.scrollBox}>
          <RubberBandScroll>
            <table style={s.table}>
            <thead>
              <tr>
                <th style={s.th}>Regime</th>
                <th style={s.th}>Perigee x Apogee (km)</th>
                <th style={s.th}>Inc</th>
                <th style={s.th}>Action</th>
              </tr>
            </thead>
            <tbody>
              {ORBIT_REGIME_GUIDE.map((entry) => (
                <tr key={entry.id}>
                  <td style={s.td}>{entry.name}</td>
                  <td style={s.td}>{entry.perigeeKm} x {entry.apogeeKm}</td>
                  <td style={s.td}>{entry.inclinationDeg} deg</td>
                  <td style={s.td}>
                    <button
                      id={`orbit_guide.apply_${entry.id}`}
                      data-testid="orbit_guide.apply"
                      type="button"
                      style={s.secondaryBtn}
                      onClick={() => {
                        onSelectRegime(entry.perigeeKm, entry.apogeeKm, entry.eccentricity, entry.inclinationDeg);
                        onClose();
                      }}
                    >
                      Apply
                    </button>
                  </td>
                </tr>
              ))}
            </tbody>
            </table>
          </RubberBandScroll>
        </div>
      </div>
    </MaskRevealDialog>
  );
}

interface QuickGuideModalProps {
  open: boolean;
  onClose: () => void;
  onLoadTutorial: (presetId: string) => void;
}

export function QuickGuideModal({ open, onClose, onLoadTutorial }: QuickGuideModalProps): React.ReactElement | null {
  if (!open) return null;
  const cases = [
    { id: "falcon_9", title: "Falcon 9 Reusable LEO", detail: "9x Merlin 1D + MVac, ASDS recovery, subcooled RP-1." },
    { id: "electron", title: "Electron SmallSat SSO", detail: "9x Rutherford electric pump, CFRP tanks, parachute catch." },
    { id: "saturn_v", title: "Saturn V Heavy Lift", detail: "5x F-1 + 5x J-2 + 1x J-2 Apollo lunar reference." },
    { id: "sls_block_1", title: "SLS Block 1", detail: "4x RS-25 core + 2x 5-segment SRBs heavy reference." },
  ];
  return (
    <MaskRevealDialog open={open} onClose={onClose} title="RocketAutoDesigner Reference Presets">
      <div style={s.pageStack}>
        <p style={s.mutedText}>Load a reference launch vehicle or jump straight to Aero &amp; CFD analysis from any sized stack.</p>
        {cases.map((item) => (
          <div key={item.id} style={s.subCard}>
            <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center", gap: "0.75rem" }}>
              <div>
                <div style={{ fontWeight: 600 }}>{item.title}</div>
                <div style={s.mutedText}>{item.detail}</div>
              </div>
              <button
                id={`quick_guide.load_${item.id}`}
                data-testid="quick_guide.load"
                type="button"
                style={s.primaryBtn}
                onClick={() => {
                  onLoadTutorial(item.id);
                  onClose();
                }}
              >
                Load
              </button>
            </div>
          </div>
        ))}
      </div>
    </MaskRevealDialog>
  );
}

interface ProvenanceModalProps {
  target: InspectorTarget | null;
  onClose: () => void;
}

export function ProvenanceModal({ target, onClose }: ProvenanceModalProps): React.ReactElement | null {
  if (!target) return null;
  const prov = target.provenance;
  return (
    <MaskRevealDialog open={Boolean(target)} onClose={onClose} title={`${target.entityName}: ${target.fieldLabel}`}>
      <div style={s.pageStack}>
        <div style={s.subCard}>
          <div style={s.kpiLabel}>Status</div>
          <div style={{ fontWeight: 600 }}>{prov.status}</div>
          <div style={{ marginTop: "0.4rem", fontWeight: 600 }}>
            Value: {String(prov.value)} {prov.canonical_unit}
          </div>
        </div>
        {prov.citation && (
          <div style={s.subCard}>
            <div style={s.kpiLabel}>Primary Citation</div>
            <div style={{ fontWeight: 600 }}>{prov.citation.document_title}</div>
            {prov.citation.author && <div style={s.mutedText}>Author: {prov.citation.author}</div>}
            {prov.citation.direct_url && (
              <a
                id="provenance.open_link"
                href={prov.citation.direct_url}
                target="_blank"
                rel="noreferrer"
                style={{ color: "var(--ui-accent)", fontSize: "0.8125rem" }}
              >
                Reference Source
              </a>
            )}
          </div>
        )}
        {prov.derivation && (
          <div style={s.subCard}>
            <div style={s.kpiLabel}>Governing Equation</div>
            <code style={{ fontSize: "0.8rem" }}>{prov.derivation.governing_equation}</code>
          </div>
        )}
      </div>
    </MaskRevealDialog>
  );
}

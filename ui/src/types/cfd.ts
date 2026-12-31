export type NoseconeShape = "conic" | "ogive" | "von_karman" | "lv_haack";
export type MeshPreset = "Coarse" | "Medium" | "Fine";
export type OpenFoamDialect = "esi" | "foundation";
export type TurbulenceModel = "kOmegaSST" | "SpalartAllmaras";
export type SurfaceShadingMode = "cp" | "axial" | "wireframe";

export interface GeometryParams {
  noseconeShape: NoseconeShape;
  noseconeLength: number;
  bodyLength: number;
  diameter: number;
  finCount: number;
  finSpan: number;
  finRootChord: number;
  finTipChord: number;
  finSweep: number;
  finThickness: number;
  boattailEnabled: boolean;
  boattailLength: number;
  boattailAftDiameter: number;
}

export interface Mesh3dPayload {
  positions: number[];
  indices: number[];
  cpScalars: number[];
  cpRange: [number, number];
  cpSource: string;
  axialScalars: number[];
  bounds: [number, number, number, number, number, number];
  vertexCount: number;
  faceCount: number;
}

export interface CfdGeometryResponse {
  ok: boolean;
  message: string;
  orkParams?: GeometryParams;
  metrics: {
    panelCount: number;
    vertexCount: number;
    lengthMeters: number;
    spanMeters: number;
    wettedAreaM2: number;
    frontalAreaM2: number;
    isManifold: boolean;
  };
  previewSvg: string;
  mesh3d: Mesh3dPayload;
}

export interface AccuracyEnvelope {
  regimeLabel: string;
  cdTolerancePct: number;
  xcpToleranceCalibers: number;
  caution: string;
}

export interface AnalyticalEvaluation {
  mach: number;
  alphaDeg: number;
  regime: string;
  cd: number;
  cd0: number;
  cdi: number;
  cl: number;
  cn: number;
  cnAlphaPerRad: number;
  xcpMeters: number;
  xcpCalibers: number;
  referenceAreaM2: number;
  diameterM: number;
  totalLengthM: number;
  envelope: AccuracyEnvelope;
  components: {
    noseCnAlpha: number;
    noseXcpM: number;
    boattailCnAlpha: number;
    boattailXcpM: number;
    finsCnAlpha: number;
    finsXcpM: number;
    bodyFinInterferenceKfb: number;
  };
}

export interface ConditionReport {
  mach: number;
  speedOfSoundMps: number;
  solver: string;
  solverVerified: boolean;
  regime: string;
  compressible: boolean;
  steady: boolean;
  temperatureK: number;
  pressurePa: number;
  densityKgM3: number;
  dynamicPressurePa: number;
  reynolds: number;
  firstLayerMeters: number;
  warnings: string[];
  physics: string;
}

export interface EnvelopeCurvePoint {
  altitudeKm: number;
  mach: number;
}

export interface CfdConditionResponse {
  ok: boolean;
  message: string;
  warnings: string[];
  condition: ConditionReport;
  analytical: AnalyticalEvaluation;
  envelopeCurve: EnvelopeCurvePoint[];
}

export interface CfdSampleSummary {
  id: string;
  label: string;
  mach: number;
  solver: string;
  regime: string;
  meshCells: number;
  iterations: number;
}

export interface ResidualSeries {
  field: string;
  times: number[];
  values: number[];
}

export interface AnalyticalComparisonRow {
  caseName: string;
  solver: string;
  mach: number;
  alphaDeg: number;
  regime: string;
  cfdCd: number;
  analyticalCd: number;
  cdDeltaPct: number;
  cfdCl: number;
  analyticalCl: number;
  cfdXcpMeters: number | null;
  analyticalXcpMeters: number;
  xcpDeltaCalibers: number | null;
  envelopeBand: string;
  withinEnvelope: boolean;
  badge: string;
  caution: string;
}

export interface ParsedCaseSummary {
  caseName: string;
  solver: string;
  regime: string;
  mach: number;
  alphaDeg: number;
  velocityMps: number;
  dynamicPressurePa: number;
  meshCells: number;
  iterations: number;
  coefficients: {
    cd: number;
    cl: number;
    cs: number;
    cm: [number, number, number];
    normalForceCoeff: number;
    centerOfPressureX: number | null;
  };
  residuals: ResidualSeries[];
  analyticalComparison: AnalyticalComparisonRow[];
  summary: {
    totalCases: number;
    passCount: number;
    cautionCount: number;
  };
  logLines: string[];
}

export interface CfdSampleResponse {
  ok: boolean;
  caseSummary: ParsedCaseSummary;
  mesh3d: Mesh3dPayload;
}

export interface CfdValidationResponse {
  ok: boolean;
  rows: Array<{ benchmark: string; metric: string; referenceValue: string }>;
  coneWaveCurve: Array<[number, number]>;
}

export interface CfdExportResponse {
  ok: boolean;
  message: string;
  caseDirName: string;
  solver: string;
  regime: string;
  files: string[];
  zipBase64: string;
  zipFilename: string;
}

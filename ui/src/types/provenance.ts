export type ProvenanceStatus =
  | "primary_source"
  | "record_reference"
  | "derived"
  | "estimated"
  | "nominal_placeholder";

export function provenanceStatusLabel(status: ProvenanceStatus): string {
  switch (status) {
    case "primary_source":
      return "Verified primary source";
    case "record_reference":
      return "Cited reference (page not verified)";
    case "derived":
      return "Derived";
    case "estimated":
      return "Estimated";
    case "nominal_placeholder":
      return "Nominal placeholder";
  }
}

export interface Citation {
  document_title: string;
  author?: string;
  publisher?: string;
  publication_year?: number;
  page_number?: number;
  table_or_figure?: string;
  direct_url?: string;
  document_id?: string;
  excerpt?: string;
  as_of?: string;
}

export interface Derivation {
  governing_equation: string;
  input_parameters: Record<string, string | number>;
  assumptions: string[];
  solver_method: string;
  confidence_rating: "high" | "medium" | "low" | string;
}

export interface ProvenanceValue<T> {
  value: T;
  canonical_unit: string;
  status: ProvenanceStatus;
  citation?: Citation | null;
  derivation?: Derivation | null;
  notes?: string | null;
}

export interface InspectorTarget {
  entityName: string;
  fieldLabel: string;
  fieldKey: string;
  provenance: ProvenanceValue<unknown>;
}

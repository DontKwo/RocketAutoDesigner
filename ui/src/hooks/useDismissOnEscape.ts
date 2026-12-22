import { useEffect } from "react";

export function useDismissOnEscape(active: boolean, onDismiss: () => void): void {
  useEffect(() => {
    if (!active) return undefined;
    const handler = (event: KeyboardEvent): void => {
      if (event.key === "Escape") onDismiss();
    };
    window.addEventListener("keydown", handler);
    return (): void => window.removeEventListener("keydown", handler);
  }, [active, onDismiss]);
}

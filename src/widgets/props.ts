import type { WidgetInstance } from "../lib/api";

/** Props every widget kind receives. */
export type KindProps = {
  w: WidgetInstance;
  kind: string;
  cfg: any;
  save: (patch: Record<string, any>) => void;
  width: number;
  height: number;
  /** WidgetStyle.variant: the visual style picked in the inspector. */
  variant: string;
  /** False when the widget's own animations are turned off. */
  animate: boolean;
};

import React from "react";
import { TOOLTIP_REGISTRY } from "../../config/tooltipRegistry";
import { DEFAULT_ADVANCED_MODEL_DEFAULTS } from "../../config/formatters";
import { convertFromSi, convertToSi, unitLabel, type UnitSystem } from "../../config/units";
import type { AdvancedModelDefaults, VehicleConfiguration } from "../../types/sizing";

interface AdvancedDefaultsPanelProps {
  config: VehicleConfiguration;
  onChangeConfig: (next: VehicleConfiguration) => void;
  unitSystem: UnitSystem;
}

export const AdvancedDefaultsPanel: React.FC<AdvancedDefaultsPanelProps> = ({
  config,
  onChangeConfig,
  unitSystem,
}) => {
  const adv: AdvancedModelDefaults = config.advanced_defaults ?? DEFAULT_ADVANCED_MODEL_DEFAULTS;

  const updateAdv = (patch: Partial<AdvancedModelDefaults>): void => {
    onChangeConfig({
      ...config,
      advanced_defaults: { ...adv, ...patch },
    });
  };

  return (
    <div className="surface-card p-3 space-y-3 border border-slate-700/80">
      <div className="flex flex-wrap items-center justify-between gap-2">
        <div>
          <h4 className="text-xs font-bold tracking-tight text-cyan-300">
            Advanced Physics, Structural, Packing & Cost Model Defaults
          </h4>
          <p className="text-xs text-slate-400">
            All structural tank equations, staging separation parameters, TVC packing clearances, and CER cost rates can be tuned here.
          </p>
        </div>
        <button
          id="advanced_defaults.reset_btn"
          type="button"
          onClick={() => onChangeConfig({ ...config, advanced_defaults: { ...DEFAULT_ADVANCED_MODEL_DEFAULTS } })}
          title={TOOLTIP_REGISTRY["advanced.reset_defaults"]}
          className="btn-secondary text-xs px-2.5 py-1"
        >
          Reset Model Defaults
        </button>
      </div>

      <div className="grid grid-cols-1 sm:grid-cols-2 gap-2.5 text-xs">
        <div className="flex flex-col justify-between rounded-lg border border-slate-800 bg-slate-900/60 p-2.5 shadow-sm">
          <div className="min-h-[2rem] flex items-center">
            <label className="text-micro font-semibold text-slate-300 leading-tight" title={TOOLTIP_REGISTRY["advanced.ullage_pressure_pa"]}>
              Ullage Pressure ({unitLabel("pressure", unitSystem)})
            </label>
          </div>
          <input
            id="advanced_defaults.ullage_pressure_pa"
            aria-label={TOOLTIP_REGISTRY["advanced.ullage_pressure_pa"]}
            onWheel={(e: React.WheelEvent<HTMLInputElement>): void => e.currentTarget.blur()}
            type="number"
            step={1}
            value={Number(convertFromSi(adv.ullage_pressure_pa, "pressure", unitSystem).toFixed(1))}
            onChange={(e) =>
              updateAdv({ ullage_pressure_pa: Math.max(50_000, convertToSi(Number(e.target.value) || 0, "pressure", unitSystem)) })
            }
            className="input-field mt-1.5 w-full font-mono text-xs"
          />
        </div>
        <div className="flex flex-col justify-between rounded-lg border border-slate-800 bg-slate-900/60 p-2.5 shadow-sm">
          <div className="min-h-[2rem] flex items-center">
            <label className="text-micro font-semibold text-slate-300 leading-tight" title={TOOLTIP_REGISTRY["advanced.ullage_volume_frac"]}>
              Tank Ullage Volume (%)
            </label>
          </div>
          <input
            id="advanced_defaults.ullage_volume_frac"
            aria-label={TOOLTIP_REGISTRY["advanced.ullage_volume_frac"]}
            onWheel={(e: React.WheelEvent<HTMLInputElement>): void => e.currentTarget.blur()}
            type="number"
            step={0.5}
            min={0.5}
            max={15}
            value={Number((adv.ullage_volume_frac * 100).toFixed(1))}
            onChange={(e) =>
              updateAdv({ ullage_volume_frac: Math.max(0.005, Math.min(0.15, (Number(e.target.value) || 3) / 100)) })
            }
            className="input-field mt-1.5 w-full font-mono text-xs"
          />
        </div>
        <div className="flex flex-col justify-between rounded-lg border border-slate-800 bg-slate-900/60 p-2.5 shadow-sm">
          <div className="min-h-[2rem] flex items-center">
            <label className="text-micro font-semibold text-slate-300 leading-tight" title={TOOLTIP_REGISTRY["advanced.burst_safety_factor"]}>
              Burst Safety Factor
            </label>
          </div>
          <input
            id="advanced_defaults.burst_safety_factor"
            aria-label={TOOLTIP_REGISTRY["advanced.burst_safety_factor"]}
            onWheel={(e: React.WheelEvent<HTMLInputElement>): void => e.currentTarget.blur()}
            type="number"
            step={0.05}
            min={1.05}
            max={2.5}
            value={Number(adv.burst_safety_factor.toFixed(2))}
            onChange={(e) =>
              updateAdv({ burst_safety_factor: Math.max(1.05, Math.min(2.5, Number(e.target.value) || 1.4)) })
            }
            className="input-field mt-1.5 w-full font-mono text-xs"
          />
        </div>
        <div className="flex flex-col justify-between rounded-lg border border-slate-800 bg-slate-900/60 p-2.5 shadow-sm">
          <div className="min-h-[2rem] flex items-center">
            <label className="text-micro font-semibold text-slate-300 leading-tight" title={TOOLTIP_REGISTRY["advanced.buckling_knockdown_gamma"]}>
              Buckling Knockdown
            </label>
          </div>
          <input
            id="advanced_defaults.buckling_knockdown_gamma"
            aria-label={TOOLTIP_REGISTRY["advanced.buckling_knockdown_gamma"]}
            onWheel={(e: React.WheelEvent<HTMLInputElement>): void => e.currentTarget.blur()}
            type="number"
            step={0.02}
            min={0.1}
            max={0.9}
            value={Number(adv.buckling_knockdown_gamma.toFixed(2))}
            onChange={(e) =>
              updateAdv({ buckling_knockdown_gamma: Math.max(0.1, Math.min(0.9, Number(e.target.value) || 0.38)) })
            }
            className="input-field mt-1.5 w-full font-mono text-xs"
          />
        </div>
        <div className="flex flex-col justify-between rounded-lg border border-slate-800 bg-slate-900/60 p-2.5 shadow-sm">
          <div className="min-h-[2rem] flex items-center">
            <label className="text-micro font-semibold text-slate-300 leading-tight" title={TOOLTIP_REGISTRY["advanced.cold_sep_ullage_s"]}>
              Cold Ullage Time (s)
            </label>
          </div>
          <input
            id="advanced_defaults.cold_sep_ullage_s"
            aria-label={TOOLTIP_REGISTRY["advanced.cold_sep_ullage_s"]}
            onWheel={(e: React.WheelEvent<HTMLInputElement>): void => e.currentTarget.blur()}
            type="number"
            step={0.5}
            min={0}
            max={20}
            value={Number(adv.cold_sep_ullage_s.toFixed(1))}
            onChange={(e) =>
              updateAdv({ cold_sep_ullage_s: Math.max(0, Math.min(20, Number(e.target.value) || 0)) })
            }
            className="input-field mt-1.5 w-full font-mono text-xs"
          />
        </div>
        <div className="flex flex-col justify-between rounded-lg border border-slate-800 bg-slate-900/60 p-2.5 shadow-sm">
          <div className="min-h-[2rem] flex items-center">
            <label className="text-micro font-semibold text-slate-300 leading-tight" title={TOOLTIP_REGISTRY["advanced.cold_interstage_mass_kg"]}>
              Cold Interstage ({unitLabel("mass", unitSystem)})
            </label>
          </div>
          <input
            id="advanced_defaults.cold_interstage_mass_kg"
            aria-label={TOOLTIP_REGISTRY["advanced.cold_interstage_mass_kg"]}
            onWheel={(e: React.WheelEvent<HTMLInputElement>): void => e.currentTarget.blur()}
            type="number"
            step={10}
            min={0}
            value={Math.round(convertFromSi(adv.cold_interstage_mass_kg, "mass", unitSystem))}
            onChange={(e) =>
              updateAdv({ cold_interstage_mass_kg: Math.max(0, convertToSi(Number(e.target.value) || 0, "mass", unitSystem)) })
            }
            className="input-field mt-1.5 w-full font-mono text-xs"
          />
        </div>
        <div className="flex flex-col justify-between rounded-lg border border-slate-800 bg-slate-900/60 p-2.5 shadow-sm">
          <div className="min-h-[2rem] flex items-center">
            <label className="text-micro font-semibold text-slate-300 leading-tight" title={TOOLTIP_REGISTRY["advanced.hot_staging_ring_mass_kg"]}>
              Hot-Stage Ring ({unitLabel("mass", unitSystem)})
            </label>
          </div>
          <input
            id="advanced_defaults.hot_staging_ring_mass_kg"
            aria-label={TOOLTIP_REGISTRY["advanced.hot_staging_ring_mass_kg"]}
            onWheel={(e: React.WheelEvent<HTMLInputElement>): void => e.currentTarget.blur()}
            type="number"
            step={25}
            min={0}
            value={Math.round(convertFromSi(adv.hot_staging_ring_mass_kg, "mass", unitSystem))}
            onChange={(e) =>
              updateAdv({ hot_staging_ring_mass_kg: Math.max(0, convertToSi(Number(e.target.value) || 0, "mass", unitSystem)) })
            }
            className="input-field mt-1.5 w-full font-mono text-xs"
          />
        </div>
        <div className="flex flex-col justify-between rounded-lg border border-slate-800 bg-slate-900/60 p-2.5 shadow-sm">
          <div className="min-h-[2rem] flex items-center">
            <label className="text-micro font-semibold text-slate-300 leading-tight" title={TOOLTIP_REGISTRY["advanced.learning_rate"]}>
              Learning Curve (%)
            </label>
          </div>
          <input
            id="advanced_defaults.learning_rate"
            aria-label={TOOLTIP_REGISTRY["advanced.learning_rate"]}
            onWheel={(e: React.WheelEvent<HTMLInputElement>): void => e.currentTarget.blur()}
            type="number"
            step={1}
            min={65}
            max={99}
            value={Math.round(adv.learning_rate * 100)}
            onChange={(e) =>
              updateAdv({ learning_rate: Math.max(0.65, Math.min(0.99, (Number(e.target.value) || 85) / 100)) })
            }
            className="input-field mt-1.5 w-full font-mono text-xs"
          />
        </div>
        <div className="flex flex-col justify-between rounded-lg border border-slate-800 bg-slate-900/60 p-2.5 shadow-sm">
          <div className="min-h-[2rem] flex items-center">
            <label className="text-micro font-semibold text-slate-300 leading-tight" title={TOOLTIP_REGISTRY["advanced.launch_ops_base_usd"]}>
              Launch Ops Base ($M)
            </label>
          </div>
          <input
            id="advanced_defaults.launch_ops_base_usd"
            aria-label={TOOLTIP_REGISTRY["advanced.launch_ops_base_usd"]}
            onWheel={(e: React.WheelEvent<HTMLInputElement>): void => e.currentTarget.blur()}
            type="number"
            step={0.1}
            min={0}
            value={Number((adv.launch_ops_base_usd / 1e6).toFixed(2))}
            onChange={(e) =>
              updateAdv({ launch_ops_base_usd: Math.max(0, (Number(e.target.value) || 0) * 1e6) })
            }
            className="input-field mt-1.5 w-full font-mono text-xs"
          />
        </div>
        <div className="flex flex-col justify-between rounded-lg border border-slate-800 bg-slate-900/60 p-2.5 shadow-sm">
          <div className="min-h-[2rem] flex items-center">
            <label className="text-micro font-semibold text-slate-300 leading-tight" title={TOOLTIP_REGISTRY["advanced.range_fee_usd"]}>
              Range Fee ($M/flt)
            </label>
          </div>
          <input
            id="advanced_defaults.range_fee_usd"
            aria-label={TOOLTIP_REGISTRY["advanced.range_fee_usd"]}
            onWheel={(e: React.WheelEvent<HTMLInputElement>): void => e.currentTarget.blur()}
            type="number"
            step={0.1}
            min={0}
            value={Number((adv.range_fee_usd / 1e6).toFixed(2))}
            onChange={(e) =>
              updateAdv({ range_fee_usd: Math.max(0, (Number(e.target.value) || 0) * 1e6) })
            }
            className="input-field mt-1.5 w-full font-mono text-xs"
          />
        </div>
        <div className="flex flex-col justify-between rounded-lg border border-slate-800 bg-slate-900/60 p-2.5 shadow-sm">
          <div className="min-h-[2rem] flex items-center">
            <label className="text-micro font-semibold text-slate-300 leading-tight" title={TOOLTIP_REGISTRY["advanced.tvc_angle_deg"]}>
              Packing TVC Angle (deg)
            </label>
          </div>
          <input
            id="advanced_defaults.tvc_angle_deg"
            aria-label={TOOLTIP_REGISTRY["advanced.tvc_angle_deg"]}
            onWheel={(e: React.WheelEvent<HTMLInputElement>): void => e.currentTarget.blur()}
            type="number"
            step={0.5}
            min={0}
            max={20}
            value={Number(adv.tvc_angle_deg.toFixed(1))}
            onChange={(e) =>
              updateAdv({ tvc_angle_deg: Math.max(0, Math.min(20, Number(e.target.value) || 0)) })
            }
            className="input-field mt-1.5 w-full font-mono text-xs"
          />
        </div>
        <div className="flex flex-col justify-between rounded-lg border border-slate-800 bg-slate-900/60 p-2.5 shadow-sm">
          <div className="min-h-[2rem] flex items-center">
            <label className="text-micro font-semibold text-slate-300 leading-tight" title={TOOLTIP_REGISTRY["advanced.no_touch_margin_m"]}>
              No-Touch Margin ({unitLabel("small_length", unitSystem)})
            </label>
          </div>
          <input
            id="advanced_defaults.no_touch_margin_m"
            aria-label={TOOLTIP_REGISTRY["advanced.no_touch_margin_m"]}
            onWheel={(e: React.WheelEvent<HTMLInputElement>): void => e.currentTarget.blur()}
            type="number"
            step={0.25}
            min={0}
            value={Number(convertFromSi(adv.no_touch_margin_m, "small_length", unitSystem).toFixed(2))}
            onChange={(e) =>
              updateAdv({ no_touch_margin_m: Math.max(0, convertToSi(Number(e.target.value) || 0, "small_length", unitSystem)) })
            }
            className="input-field mt-1.5 w-full font-mono text-xs"
          />
        </div>
        <div className="flex flex-col justify-between rounded-lg border border-slate-800 bg-slate-900/60 p-2.5 shadow-sm">
          <div className="min-h-[2rem] flex items-center">
            <label className="text-micro font-semibold text-slate-300 leading-tight" title={TOOLTIP_REGISTRY["advanced.skirt_clearance_m"]}>
              Skirt Clearance ({unitLabel("small_length", unitSystem)})
            </label>
          </div>
          <input
            id="advanced_defaults.skirt_clearance_m"
            aria-label={TOOLTIP_REGISTRY["advanced.skirt_clearance_m"]}
            onWheel={(e: React.WheelEvent<HTMLInputElement>): void => e.currentTarget.blur()}
            type="number"
            step={0.25}
            min={0}
            value={Number(convertFromSi(adv.skirt_clearance_m, "small_length", unitSystem).toFixed(2))}
            onChange={(e) =>
              updateAdv({ skirt_clearance_m: Math.max(0, convertToSi(Number(e.target.value) || 0, "small_length", unitSystem)) })
            }
            className="input-field mt-1.5 w-full font-mono text-xs"
          />
        </div>
        <div className="flex flex-col justify-between rounded-lg border border-slate-800 bg-slate-900/60 p-2.5 shadow-sm">
          <div className="min-h-[2rem] flex items-center">
            <label className="text-micro font-semibold text-slate-300 leading-tight" title={TOOLTIP_REGISTRY["advanced.skirt_wall_thickness_m"]}>
              Skirt Wall ({unitLabel("small_length", unitSystem)})
            </label>
          </div>
          <input
            id="advanced_defaults.skirt_wall_thickness_m"
            aria-label={TOOLTIP_REGISTRY["advanced.skirt_wall_thickness_m"]}
            onWheel={(e: React.WheelEvent<HTMLInputElement>): void => e.currentTarget.blur()}
            type="number"
            step={0.1}
            min={0.1}
            value={Number(convertFromSi(adv.skirt_wall_thickness_m, "small_length", unitSystem).toFixed(2))}
            onChange={(e) =>
              updateAdv({ skirt_wall_thickness_m: Math.max(0.005, convertToSi(Number(e.target.value) || 0, "small_length", unitSystem)) })
            }
            className="input-field mt-1.5 w-full font-mono text-xs"
          />
        </div>
        <div className="flex flex-col justify-between rounded-lg border border-slate-800 bg-slate-900/60 p-2.5 shadow-sm">
          <div className="min-h-[2rem] flex items-center">
            <label className="text-micro font-semibold text-slate-300 leading-tight" title={TOOLTIP_REGISTRY["advanced.gimbal_lever_arm_ratio"]}>
              Gimbal Arm Ratio (L/D)
            </label>
          </div>
          <input id="advanced_defaults.gimbal_lever_arm_ratio" aria-label={TOOLTIP_REGISTRY["advanced.gimbal_lever_arm_ratio"]} onWheel={(e: React.WheelEvent<HTMLInputElement>): void => e.currentTarget.blur()} type="number" step={0.05} min={0.2} max={2.0} value={Number(adv.gimbal_lever_arm_ratio.toFixed(2))} onChange={(e) => updateAdv({ gimbal_lever_arm_ratio: Math.max(0.2, Math.min(2.0, Number(e.target.value) || 0.85)) })} className="input-field mt-1.5 w-full font-mono text-xs" />
        </div>
      </div>
    </div>
  );
};

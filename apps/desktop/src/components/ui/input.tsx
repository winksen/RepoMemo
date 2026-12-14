import { forwardRef, useId, type ReactNode } from "react";
import { cn } from "../../lib/utils";

export interface InputProps extends Omit<React.InputHTMLAttributes<HTMLInputElement>, "prefix"> {
  /** Text inside the field before the value (`https://`); it is read with the field. */
  prefix?: ReactNode;
  /** The unit inside the field after the value (`tokens`, `per day`, `MB`); it is read with the field. */
  suffix?: ReactNode;
}

/** The shared text-field treatment for short form values, with an optional prefix or unit drawn inside its border. */
export const Input = forwardRef<HTMLInputElement, InputProps>(({ className, prefix, suffix, ...props }, ref) => {
  const id = useId();
  if (prefix == null && suffix == null) return <input className={cn("rm-input", className)} ref={ref} {...props} />;
  const describedBy = [props["aria-describedby"], prefix != null ? `${id}-prefix` : undefined, suffix != null ? `${id}-suffix` : undefined].filter(Boolean).join(" ") || undefined;
  return <span className={cn("rm-input-affix", className)} data-disabled={props.disabled ? "" : undefined}>
    {prefix != null ? <span className="rm-input-affix-text" id={`${id}-prefix`}>{prefix}</span> : null}
    <input className="rm-input" ref={ref} {...props} aria-describedby={describedBy} />
    {suffix != null ? <span className="rm-input-affix-text" id={`${id}-suffix`}>{suffix}</span> : null}
  </span>;
});
Input.displayName = "Input";

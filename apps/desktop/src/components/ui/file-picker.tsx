import { UploadSimpleIcon as IconUpload } from "@phosphor-icons/react";
import { forwardRef, type InputHTMLAttributes, type ReactNode } from "react";
import { cn } from "../../lib/utils";
import { ICON_SIZE } from "./icon";

export interface FilePickerProps extends Omit<InputHTMLAttributes<HTMLInputElement>, "title" | "type"> {
  "aria-label": string;
  /** The muted line under the title: what is accepted, or how the upload goes. */
  hint: ReactNode;
  /** What to choose, or the name of what was chosen. */
  title: ReactNode;
}

/** The one file upload box: the native input covers it, so a click, the keyboard and a dropped file all reach it. */
export const FilePicker = forwardRef<HTMLInputElement, FilePickerProps>(({ className, hint, title, ...props }, ref) => (
  <label className={cn("rm-file-picker", className)}>
    <input className="rm-file-picker-input" ref={ref} type="file" {...props} />
    <span className="rm-file-picker-icon"><IconUpload size={ICON_SIZE.lg} /></span>
    <span className="rm-file-picker-copy"><strong>{title}</strong><span>{hint}</span></span>
    <span className="rm-file-picker-action">Browse</span>
  </label>
));
FilePicker.displayName = "FilePicker";

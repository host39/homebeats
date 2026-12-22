import type { ButtonHTMLAttributes, FC, PropsWithChildren } from "react";

type ButtonVariant = "primary" | "danger" | "plain";

type ButtonProps = {
  variant?: ButtonVariant;
} & ButtonHTMLAttributes<HTMLButtonElement>;

const BASE_CLASSES =
  "inline-flex min-h-9 items-center justify-center gap-2 rounded-md border px-3.5 text-[13px] font-semibold whitespace-nowrap transition disabled:opacity-50 pointer-coarse:min-h-11";

const VARIANT_CLASSES: Record<ButtonVariant, string> = {
  primary: "border-accent-strong bg-accent-strong text-on-accent hover:opacity-90",
  danger: "border-line bg-surface text-danger hover:bg-hover",
  plain: "border-line bg-surface hover:bg-hover",
};

const Button: FC<PropsWithChildren<ButtonProps>> = ({
  children,
  className,
  variant = "plain",
  type = "button",
  ...rest
}) => (
  <button
    type={type}
    className={`${BASE_CLASSES} ${VARIANT_CLASSES[variant]} ${className ?? ""}`}
    {...rest}
  >
    {children}
  </button>
);

export default Button;

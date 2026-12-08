import * as React from "react";

export type BadgeProps = {
  label: string;
  variant?: "default" | "secondary" | "destructive" | "outline";
  dot?: boolean;
  className?: string;
  onClick?: () => void;
};

export function Badge(props: BadgeProps): React.ReactNode {
  return null;
}

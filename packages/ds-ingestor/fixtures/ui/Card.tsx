import * as React from "react";

export interface CardProps {
  title: string;
  subtitle?: string;
  variant?: "elevated" | "outlined" | "subtle";
  headerAction?: React.ReactNode;
  children?: React.ReactNode;
  footer?: React.ReactNode;
  className?: string;
  onMouseEnter?: () => void;
}

export const Card = (props: CardProps): React.ReactNode => {
  return null;
};

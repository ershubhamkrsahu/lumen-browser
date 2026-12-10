import type { LucideIcon, LucideProps } from 'lucide-react';

const iconSizes = {
  xs: 12,
  sm: 14,
  md: 16,
  lg: 18,
} as const;

export type IconSize = keyof typeof iconSizes;

type IconProps = Omit<LucideProps, 'size'> & {
  as: LucideIcon;
  size?: IconSize;
};

/**
 * SF Symbols-style rendering for Lucide glyphs: rounded joins, a constant optical
 * stroke width (instead of a stroke that scales with the glyph), and semantic sizes.
 */
export function Icon({ as: Glyph, size = 'md', className = '', ...rest }: IconProps) {
  return (
    <Glyph
      {...rest}
      size={iconSizes[size]}
      strokeWidth={1.7}
      absoluteStrokeWidth
      className={['ui-icon', className].filter(Boolean).join(' ')}
      aria-hidden={rest['aria-hidden'] ?? true}
      focusable="false"
    />
  );
}

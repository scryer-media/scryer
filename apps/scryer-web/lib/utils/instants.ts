/**
 * Orders two timestamps the API sent, earliest first.
 *
 * Their text does not order them: one instant may be written with or without
 * a fraction, and with fractions of different lengths.
 */
export function compareInstants(left: string, right: string): number {
  return Date.parse(left) - Date.parse(right);
}

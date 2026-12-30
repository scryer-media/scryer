/** Whether typed digits are a whole number within the range, ends included. */
export function isWholeNumberInRange(
  digits: string,
  min: number,
  max: number,
): boolean {
  if (!/^\d+$/.test(digits)) return false;
  const value = Number(digits);
  return value >= min && value <= max;
}

/**
 * A plugin's `INFO` field: a note to read, not a setting. It never takes or
 * keeps a value.
 */
export function ConfigFieldNote({
  id,
  label,
  text,
}: {
  id: string;
  label: string;
  text: string | null;
}) {
  return (
    <div
      id={id}
      role="note"
      className="space-y-1 rounded-md border border-border bg-muted/40 px-3 py-2 text-sm md:col-span-3"
    >
      <p className="font-medium">{label}</p>
      {text ? (
        <p className="whitespace-pre-line text-muted-foreground">{text}</p>
      ) : null}
    </div>
  );
}

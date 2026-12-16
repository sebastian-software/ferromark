import examples from "../data/syntax.json";

// Only return escaped Ferriki markup produced from the fixed repository examples.
export function highlighted(text: string) {
  const sources: Record<string, string> = examples;
  const html = sources[text];
  if (typeof html !== "string") throw new Error("Missing highlighted source example");
  return html;
}

export function SourceCode({ text }: { text: string }) {
  return <pre dangerouslySetInnerHTML={{ __html: highlighted(text) }} />;
}

import { MonoCard, MonoCards } from "ferramenta-family/monografie";

import { SourceCode } from "./source";

/* ---------- Runtimes ---------- */

export function RuntimeCards() {
  return (
    <MonoCards layout="two" className="fm-code">
      <MonoCard title="First call in Rust" api="ferromark::to_html">
        <SourceCode text="rust" />
      </MonoCard>
      <MonoCard title="First call in Node.js" api="toHtml">
        <SourceCode text="node" />
      </MonoCard>
    </MonoCards>
  );
}

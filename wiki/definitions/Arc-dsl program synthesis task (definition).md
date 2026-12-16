---
type: definition
kind: object
summary: A program-synthesis task over a typed grid-transformation language at controlled compositional depth with prompts of three input-output grid pairs.
axis: [data, target]
source: "[[ma2026irreducible]]"
locator: "Section 2.1"
review: draft
---

An **arc-dsl program synthesis task** is a task in which the target is a program of controlled compositional depth written in arc-dsl, a domain-specific language of 119 typed primitives operating on two-dimensional integer grids, and the prompt shows three input-output grid pairs. Programs are sampled at depth from 1 to 5 with a branching constraint that rules out degenerate linear chains; the prompt asks for a program consistent with the three shown pairs, and correctness is evaluated on 22 additional held-out input-output pairs. Evaluation uses 500 held-out tasks per depth.

```quote
a domain-specific language of 119 typed primitives operating on integer grids (color modification, spatial operations, etc). A Grid is the two-dimensional integer array used as task input and output; non-Grid types are intermediate values such as Integer, IntegerTuple, and Objects (connected components). [...] Programs are sampled at controlled compositional depth $d\in\{1,\ldots,5\}$, with a branching constraint that prevents degenerate linear chains. Each task presents 3 input-output grid pairs and correctness is evaluated on 22 additional held-out pairs (Appendix A). Evaluation uses 500 held-out tasks per depth.
```

## Remarks

- The source adds two properties that the task definition alone does not require: structural irreducibility (no shallower program computes the same function on the diagnostic pool) and observational irreducibility (no shallower program fits the three shown input-output pairs). These are experimental controls on which examples are shown, described in the result [[Irreducible supervised examples are needed for compositional generalization in program synthesis]].
- The source models are fine-tuned pretrained transformer language models: Qwen3-8B is the primary model, with replications on Qwen3-4B, Qwen3-32B and Llama-3.1-8B. The source reports that the base model has zero capability on arc-dsl before fine-tuning (Abstract, Section 5.1).

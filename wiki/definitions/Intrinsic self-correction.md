---
type: definition
kind: procedure
summary: "Self-correction in which the model revises its own answer using only its own feedback, without external or human feedback or oracle answer labels."
axis: algorithm
source: "[[huang2023correct]]"
locator: "Section 2"
review: draft
---

**Intrinsic self-correction** is self-correction of a model's answer without any external or human feedback and without oracle labels of answer correctness: the model itself decides whether to revise or stop. It is contrasted with self-correction that uses oracle labels to decide when to stop or external feedback about the answer.

```quote
However, in practice, high-quality external feedback such as answer correctness is often unavailable. For effective self-correction, the ability to judge the correctness of an answer is crucial and should ideally be performed by the LLM itself.
Consequently, our focus shifts to self-correction without any external or human feedback. We term this setting intrinsic self-correction. For brevity, unless explicitly stated otherwise (e.g., self-correction with oracle feedback),
all references to “self-correction” in the remainder of this paper pertain to intrinsic self-correction.
```

## Remarks

- The paper evaluates the procedure by prompting a model to review and revise its answer, then comparing accuracy with the initial answer across several self-correction prompts ([[huang2023correct]], Sections 3.1 and 3.2).
- With oracle labels the same setup improves accuracy, which the paper attributes to the label deciding when to stop rather than to the model judging its own reasoning ([[huang2023correct]], Section 3.2).
- The procedure is iterative revision of one solution rather than independent sampling; the paper compares it in a separate experiment with multi-agent debate and self-consistency (Sections 3 and 4).

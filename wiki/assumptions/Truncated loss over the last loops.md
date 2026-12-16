---
type: assumption
summary: The training loss averages predictions over only the last T loop iterations of a q-loop rollout, from iteration max(q-T,0) to q.
axis: objective
source: "[[yang2024looped]]"
locator: "Section 4, Eq. (1)"
review: draft
---

**Truncated loss over the last loops** is the training objective that unrolls a looped transformer for $q$ iterations but measures the loss only on the outputs of the last $T$ iterations, from $q_0=\max(q-T,0)$ to $q$, averaged over those iterations and over the prompt prefixes. Earlier loop outputs do not enter the loss. The source borrows the idea from truncated backpropagation through time to save memory.

```quote
where we only measure the loss of the transformer over all prompt prefixes with loop iteration $b_{0}$ to $b$, with $b_{0}=\max(b-T,0)$. This truncated loss is inspired by the truncated backpropagation through time (Hochreiter & Schmidhuber, 1997; Hinton & Sutskever, 2013) for computation saving.
```

> [!notation]
> - $q$ — the number of loop iterations unrolled during training; the source writes it `b`, which is the bias vector in the wiki.
> - $T$ — the width of the loss window, the number of final iterations whose outputs are scored.
> - $q_0$ — the first loop iteration in the loss window, $\max(q-T,0)$.

## Remarks

- The source writes the training objective in Eq. (1) of Section 4 with a squared-error loss on prompt prefixes; this note fixes only the truncation window, not the per-example loss.
- The condition leaves initialization, optimizer and data unconstrained. [[yang2024looped]] use `b=20` and `T=15` for its in-context linear regression experiments.

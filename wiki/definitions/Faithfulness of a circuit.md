---
type: definition
kind: quantity
summary: The faithfulness of a circuit is how much of the model's task performance survives when every edge outside the circuit is replaced by its activation on a corrupted input, normalized so that the whole model scores one.
source: "[[hanna2024faithfulness]]"
locator: "Sections 2 and 4.2"
review: draft
---

The **faithfulness** of a circuit $C$ on a task is the extent to which the model keeps its task performance when every edge outside $C$ is replaced by its activation on the corrupted input of the task, while the edges inside $C$ keep their activations on the clean input. It is measured as a normalized score: let $q$ be the circuit's performance on the task, and let $q_{\mathrm{c}}$ and $q_{\mathrm{n}}$ be the whole model's performance on the clean and on the corrupted inputs. The normalized faithfulness is
$$
\frac{q - q_{\mathrm{n}}}{q_{\mathrm{c}} - q_{\mathrm{n}}},
$$
so that the whole model on the clean input scores one and the model on the corrupted input scores zero. A circuit is faithful to the extent that this score is close to one.

```quote
Faithfulness: A circuit is faithful to model behavior on a task if we can corrupt all model edges outside the circuit while retaining the model’s original task performance. That is, we run our model on clean inputs $s$ but replace the activations of edges not in the circuit with activations from the model when run on corrupted inputs $s'$; see Figure 2 for details.
```

> [!notation]
> - $C$ — a circuit: a subgraph of the model's computational graph.
> - $q$ — the task performance of the circuit, with every edge outside it corrupted.
> - $q_{\mathrm{c}}$, $q_{\mathrm{n}}$ — the task performance of the whole model on the clean inputs and on the corrupted inputs.

## Remarks

The paper writes the performance of the circuit as `m`, which is the width elsewhere in this wiki, and the whole model's performance as `b` and `b'`; this note translates them into $q$, $q_{\mathrm{c}}$ and $q_{\mathrm{n}}$. The metric of the task differs between tasks, so the normalization is what makes the score comparable across them. Faithfulness is not completeness: a faithful circuit may still leave out components that inhibit the behaviour, and the paper says so. The paper's test replaces every edge outside the circuit with its corrupted activation; a test with mean or zero ablation would be a different one.

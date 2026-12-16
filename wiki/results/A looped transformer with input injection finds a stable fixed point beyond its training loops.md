---
type: result
summary: An input-injected looped transformer trained on in-context linear regression with a truncated multi-loop loss approximates a fixed point beyond its trained loops, while weight tying without injection diverges.
rigor: empirical
provenance: published
source: "[[yang2024looped]]"
locator: "Section 6, with Sections 4.1 and 4.2"
assumes: ["[[Prompts from a linear function class]]", "[[Squared loss]]", "[[Looped transformer (definition)]]", "[[Truncated loss over the last loops]]", "[[Adam]]", "[[Models are trained from scratch from random initializations]]"]
shows: []
architectures: ["[[Transformers]]"]
about: ["[[Looped transformers]]"]
review: draft
---

On in-context linear regression prompts, a looped transformer trained with input injection and the truncated loss over the last $T$ of $q$ loops approximates a stable fixed-point solution at evaluation beyond the training loop count. The source reports that the weight-tying variant without input injection diverges after the trained iterations, and that a smaller $q$ may diverge while a larger $q$ locates a fixed point that avoids divergence, at the cost of slower convergence beyond a certain value. With $q=20$ and $T=15$ the model matches the in-distribution performance of a standard unlooped transformer with roughly a twelfth of its parameters (Sections 4.1, 4.2 and 5.2; Section 6).

```quote
Through our designed training method, the looped transformer successfully approximates fixed-point solutions beyond the iterations it was trained on, effectively emulating the fixed-point iteration method within the training distribution.
```

## Method

The looped model is a GPT-2 decoder with one block, embedding dimension 256 and 8 attention heads, applied as $Y_{k+1}=M(Y_k+P)$ with input injection at every loop (Sections 4.1 and 5.1). The loss of Eq. (1) averages squared error over all prompt prefixes and over loop iterations $q_0,\ldots,q$ with $q_0=\max(q-T,0)$; the linear-regression run uses $q=20$, $T=15$, Adam with learning rate $10^{-4}$ and no weight decay (Sections 4, 4.2 and 5.1). The evaluation output is read after $k$ loops with the same weights and compared with the query label $w^\top x_{\text{query}}$; the fixed-point measurements are the test error against loop count in Figures 3, 4 and 2 (Sections 4.1, 4.2 and 5.2). Input injection is the default variant, and the weight-tying comparison removes it in the same architecture (Section 4.1).

## Remarks

- The fixed point is approximate and tied to the training distribution: the source reports an error floor and limited out-of-distribution performance on prompts with scaled inputs, saying the model emulates fixed-point iteration for the trained distribution rather than learning an algorithm that generalizes to any distribution (Section 6).
- The source also trains on sparse linear functions, decision trees and two-layer ReLU networks, and reports task-dependent optimal $q$ and $T$ (Sections 5.2 and 5.4, Figure 9).
- The paper reports no theorem about the learned update or convergence; the fixed-point behavior is empirical on the reported tasks.

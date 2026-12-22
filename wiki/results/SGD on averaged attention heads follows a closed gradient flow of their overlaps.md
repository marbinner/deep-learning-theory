---
type: result
summary: For averaged attention heads that extract a token with hidden directions, fresh-batch SGD follows, as the token dimension grows, a gradient flow in the overlaps, whose number does not depend on the dimension.
rigor: proved
kind: proposition
provenance: published
source: "[[sagitova2026specialization]]"
locator: "Propositions III.1 and III.2, Lemma A.3"
assumes: ["[[Token extraction with hidden sequence-dependent directions]]", "[[Attention heads averaged with equal weight]]", "[[Independent Gaussian attention vectors with norm of order one]]", "[[Squared loss]]", "[[Fresh-batch SGD on attention heads with learning rate over batch size below one over the token dimension]]", "[[Token dimension tends to infinity at a fixed number of tokens and heads]]"]
uses: ["[[Overlaps of attention heads with hidden directions]]"]
quantity: "[[Overlaps of attention heads with hidden directions]]"
models: ["[[Teacher-student setup]]"]
architectures: ["[[Transformers]]"]
about: ["[[Training dynamics of attention]]"]
review: draft
---

Train [[Attention heads averaged with equal weight|averaged attention heads]] on the [[Token extraction with hidden sequence-dependent directions|token extraction task]] with the [[Squared loss]] divided by the token dimension. Start from [[Independent Gaussian attention vectors with norm of order one|independent Gaussian attention vectors]] and use [[Fresh-batch SGD on attention heads with learning rate over batch size below one over the token dimension|fresh-batch SGD]]. Let the [[Token dimension tends to infinity at a fixed number of tokens and heads|token dimension tend to infinity]]. Then:

- the population loss is a function $\bar R(q,r,b,v)$ of the [[Overlaps of attention heads with hidden directions|overlaps]] $q$ and $r$, the biases $b$ and the scale $v$ alone;
- in the effective time $\tau=\eta t$, the overlaps follow the gradient flow of that function,

$$\frac{\mathrm{d}q}{\mathrm{d}\tau}=-\nabla_q\bar R,\qquad \frac{\mathrm{d}r}{\mathrm{d}\tau}=-\nabla_r\bar R,$$

and $b$ and $v$ do the same. The flow has $JF+J(J+1)/2$ variables, and at most $J+1$ more for the biases and the scale, whatever the dimension $d$.

```quote
Consider the dynamics of SGD defined by eq. (5). Let $\tau=\gamma t$ be the effective time. Then, in the space of the order parameters, the dynamics is given by [...]
```

> [!notation]
> - $J$ — the number of heads.
> - $F$ — the number of hidden directions of the data.
> - $q$ — the matrix of overlaps between the attention vectors and the hidden directions.
> - $r$ — the matrix of the parts of the attention vectors orthogonal to the hidden directions.
> - $v$ — the trained scale of the output, in the variant of the softmax that has it.
> - $\tau$ — effective training time: the learning rate times the number of steps.
> - $\bar R$ — the population loss as a function of the overlaps, the biases and the scale.

## Proof

Appendix A. The scores of the tokens are linear in Gaussian vectors, so their joint law depends on the attention vectors only through $q$ and $r$; this gives the first claim (A.1). For the second, the source checks the conditions of a general theorem on the high-dimensional limit of SGD for a finite set of statistics, and finds that the diffusion terms are of order $\eta d/B=o(1)$ (Lemma A.3).

## Remarks

- **Training time.** The convergence is in the sense of the general theorem that the proof uses: for the statistics kept inside a bounded set, at effective times that do not grow with $d$. The source states no longer horizon in this proposition. This matters because the heads start with $q$ of order $1/\sqrt d$, and the limiting flow started at $q=0$ may stay at $q=0$: see [[Attention heads separate after a time of order log d]].
- To match a simulation at finite $d$, the source starts the flow at the measured values of $q$ and $r$ rather than at their limits (Section III). It compares the two at $d=10^4$ with $T=10$ tokens, two heads and two directions, and finds very good agreement (Figure 1).
- The set where all heads have the same overlaps is invariant under the flow, because the loss does not change when heads are permuted (Lemma A.6). Heads can separate only through the small differences at initialization or through the noise of SGD.
- The model has one attention layer with a query that does not depend on the sequence, and no value matrices. The source names deeper architectures as open (Section V).

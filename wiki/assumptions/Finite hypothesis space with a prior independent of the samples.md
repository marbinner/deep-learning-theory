---
type: assumption
summary: The hypothesis space is finite and carries a prior that does not depend on the training samples, so a union bound over the space can be weighted by the prior.
axis: architecture
source: "[[lotfi2024languagemodels]]"
locator: "Theorem A.1 (Appendix A.1), with Note 0 on the finite hypothesis space"
review: draft
---

The hypothesis space $\mathcal{F}$ is finite and has a prior $\mathcal{P}$ — a probability distribution on $\mathcal{F}$ — that does not depend on the samples $x_1, \dots, x_n$. The two conditions together are what let the proof of the finite-hypothesis bound weight a union bound over the hypotheses by the prior: finiteness makes the union bound a sum, and a prior not depending on the samples can be factored through it, so the bound holds for any hypothesis, dependent on the samples or not, with the cost $\log \frac{1}{\mathcal{P}(\hat f)}$ of its description. The source's Note 0 says that every neural network trained and deployed in practice belongs to a finite hypothesis space given a fixed architecture, because weights stored at finite precision take finitely many values, and the source's prior is a Solomonoff-type prior that bounds the prior probability of a hypothesis in terms of its description length given the architecture, which does not depend on the samples.

```quote
Consider a bounded risk $R(h,x_{i})\in[a,a+\Delta]$ and a finite hypothesis space $h\in\mathcal{H}$ for which we have a prior $P(h)$ that does not depend on $\{x_{i}\}$.
```

> [!notation]
> - $\hat f$ — a hypothesis: one model of the finite hypothesis space, the function it computes.
> - $\mathcal{P}$ — a prior: the probability distribution on the hypothesis space, fixed before the samples are drawn. The source writes it `P(h)`; this note writes $\mathcal{P}$ because the wiki uses the letter `P` for a projector elsewhere.

## Remarks

- The source states the two conditions in one sentence of Theorem A.1; this note names them together because the proof uses them together — without the prior, the union bound over a finite space costs $\log |\mathcal{F}|$ and cannot single out a description, and without finiteness the prior-weighted union bound does not apply.
- The prior is not required to depend on the data through anything: it is fixed before the samples are seen, which is what distinguishes this from a data-dependent PAC-Bayes prior.
- The finiteness condition is a condition on the architecture in the wiki's sense: it restricts the function class, and the source's justification (finite-precision weights) is a statement about which networks belong to the class, not about how they were trained.
- A weaker version that keeps the prior but drops the literal finiteness replaces the sum by an integral (the PAC-Bayes route); the finite-hypothesis form is what makes the bound apply to deterministically trained models, as the source contrasts it with PAC-Bayes bounds.
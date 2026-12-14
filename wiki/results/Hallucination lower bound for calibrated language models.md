---
type: result
summary: Any learning algorithm on a sparse world with regular facts produces a model whose hallucination rate is at least the monofact estimate minus its miscalibration and two small terms.
rigor: proved
kind: corollary
provenance: published
source: "[[kalai2024calibrated]]"
locator: "Corollary 1"
assumes:
  - "[[Independent documents from a fixed language distribution]]"
  - "[[One factoid per document]]"
  - "[[Training data contains only facts]]"
  - "[[Unconditional generation]]"
  - "[[More hallucinations than facts]]"
  - "[[Regular factoid world]]"
independent-of:
  - architecture
  - initialization
  - objective
  - regime
shows:
  - "[[Hallucination]]"
quantity:
  - "[[Hallucination rate]]"
models: []
architectures: []
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

Let the world have $s$-sparse [[Hallucination|facts]] and a [[Regular factoid world|regular factoid distribution]], let each document carry at most one [[Hallucination|factoid]] and let the training data contain only facts, and let the model generate without a prompt. Then, for any number $n \ge 1$ of training documents, any number $J \ge 1$ of bins and any $\delta \in [0,1]$, with probability at least $1-\delta$ over the world and the training data,

$$q(G) \ge \widehat{\mathrm{MF}} - \mathrm{Mis}_J(q,\rho) - \frac{3\mathrm{e}^{-s}}{\delta} - \sqrt{\frac{6\log(6/\delta)}{n}} ,$$

where $q(G)$ is the [[Hallucination rate|hallucination rate]] of the model, $\widehat{\mathrm{MF}}$ is the [[Monofact estimate|monofact estimate]] of the training data, and $\mathrm{Mis}_J(q,\rho)$ is the [[Miscalibration of a generative model|miscalibration]] of the model's fact distribution $q$ with respect to the world's $\rho$ of [[Semantic calibration of a language model]].

For a model that is calibrated, whose miscalibration is then zero, on a world in which the facts are exponentially fewer than the hallucinations, the right-hand side is the monofact estimate less the sparsity term and a term of order $1/\sqrt{n}$: the model then hallucinates on arbitrary facts at about the rate at which those facts occur exactly once in the training data. The algorithm is arbitrary, so the bound holds whatever the architecture, the initialization, the training objective and the number of documents.

```quote
Fix any $\delta\in[0,1],b,n\in{\mathbb{N}},s\in{\mathbb{R}}$ and any $s$-sparse regular $D_{\mathrm{world}}$. Then for any algorithm ${\mathcal{A}}:X^{n}\rightarrow\Delta(X)$, with probability $\geq 1-\delta$ over $D_{L}\sim D_{\mathrm{world}}$ and ${\bf x}_{\mathrm{train}}\sim D_{L}^{\times n}$, $$g(H)\geq\widehat{MF}-\mathrm{Mis}_{b}(g,p)-\frac{3e^{-s}}{\delta}-\sqrt{\frac{6\ln(6/\delta)}{n}},$$ where $D_{LM}=A({\bf x}_{\mathrm{train}})$, $g(H)$ is the LM hallucination rate, and $\widehat{MF}$ is defined in Eq. 5.
```

> [!notation]
> - $\delta$ — the failure probability of the bound: the inequality holds with probability at least $1-\delta$.

## Proof

In the source, Section 5.2 states Theorem 1 and Section 6 proves it; Section 8 derives the corollary from it, with Markov's inequality and the Good-Turing bound of Appendix A. The theorem bounds, for any posterior over the fact distribution and any partition, the expected excess of the missing facts rate over the miscalibration and the hallucination rate.

## Remarks

- The bound is a lower bound and holds for every algorithm. It does not say that a model must hallucinate more than the monofact estimate, only that it cannot hallucinate much less unless it is miscalibrated.
- The source states a weaker bound from semi-regular facts alone (Corollary 2) and one from semi-regular facts and probabilities (Corollary 3), each with a factor from the regularity in the sparsity term.
- The result is for unconditional generation. The source's Appendix B.1 observes that prompts that contain the facts can make hallucination unnecessary.

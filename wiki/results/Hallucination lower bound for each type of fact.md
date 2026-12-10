---
type: result
summary: The lower bound holds for each of several types of fact at once, with the type's own monofact estimate and miscalibration and a union bound over the types.
rigor: proved
kind: corollary
provenance: published
source: "[[kalai2024calibrated]]"
locator: "Corollary 4"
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
review: draft
---

Let the factoids be split into $M$ types, each with its own [[Hallucination|facts]] and hallucinations, and suppose that for each type $i$ the world is $s$-sparse, with $|F_i| \le \mathrm{e}^{-s}|G_i|$, and has a regular factoid distribution. Let each document carry at most one factoid, let the training data contain only facts, and let the model generate without a prompt. Then for any learning algorithm, any $\delta \in (0,1]$ and any number $J$ of bins, with probability at least $1-\delta$ over the world and the training data,

$$q(G_i) \ge \widehat{\mathrm{MF}}_i - \mathrm{Mis}_{i,J}(q,\rho) - \frac{3M\mathrm{e}^{-s}}{\delta} - \sqrt{\frac{6\log(6M/\delta)}{n}} \qquad \text{for every } i \in [M],$$

where $q(G_i)$ is the [[Hallucination rate|hallucination rate]] on type $i$, $\widehat{\mathrm{MF}}_i$ is the [[Monofact estimate|monofact estimate]] of type $i$, and $\mathrm{Mis}_{i,J}(q,\rho)$ is the [[Miscalibration of a generative model|miscalibration]] of type $i$ with respect to the world's fact distribution $\rho$ of [[Semantic calibration of a language model]].

```quote
Fix any $\delta\in[0,1],b,k,n\in{\mathbb{N}},s\in{\mathbb{R}}$ and any $s$-sparse regular $D_{\mathrm{world}}$. Then for any algorithm ${\mathcal{A}}:X^{n}\rightarrow\Delta(X)$, with probability $\geq 1-\delta$ over $D_{L}\sim D_{\mathrm{world}}$ and ${\bf x}_{\mathrm{train}}\sim D_{L}^{\times n}$, $$g(H_{i})\geq\widehat{MF}_{i}-\mathrm{Mis}_{i,b}(g,p)-\frac{3ke^{-s}}{\delta}-\sqrt{\frac{6\ln(6k/\delta)}{n}}\text{ for }i=1,2,\ldots,k.$$ The proof follows trivially from Corollary 1 using the union bound and $\delta/k$ failure probability for each type of fact.
```

> [!notation]
> - $M$ — the number of types of fact.

## Proof

In the source, the proof applies the bound of [[Hallucination lower bound for calibrated language models]] to each type with failure probability $\delta/M$ and takes the union bound.

## Remarks

- The number of types enters the bound in two places, through the factor $M$ of the sparsity term and through the logarithm of $M$ in the term of order $1/\sqrt{n}$. For a fixed small number of types the bound is of the same order as the single-type bound.
- The source uses the corollary to separate the types of fact it discusses: a type whose instances tend to occur once in the training data has a high monofact estimate, and one whose instances recur has a low one. It says that references to articles and books are of the second kind, and that its argument gives no statistical reason for them to be hallucinated.

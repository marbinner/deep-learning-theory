---
type: result
summary: For a bounded-norm single-layer transformer with Lipschitz activation vanishing at zero and n > d, log(2d), its Rademacher complexity is bounded by terms in 1/sqrt(n) and 1/sqrt(n) times log n, with no dependence on sequence length.
rigor: proved
kind: corollary
provenance: published
source: "[[trauger2023sequence]]"
locator: "Corollary 4.1.1"
assumes: ["[[Token embeddings have bounded norm]]", "[[Activation is Lipschitz and vanishes at zero]]", "[[Single-layer transformer weights have bounded norms]]", "[[Sample size exceeds embedding dimension and its logarithm]]"]
independent-of: [target, initialization, objective, algorithm]
about: ["[[Generalization bounds for transformers]]"]
uses: ["[[Rademacher complexity (definition)]]"]
quantity: ["[[Rademacher complexity (definition)]]"]
models: []
architectures: ["[[Transformers]]"]
review: draft
---

Consider a single-layer scalar-output Transformer whose readout vector and weight matrices satisfy [[Single-layer transformer weights have bounded norms|the single-layer norm bounds]] with constants $\varpi,\psi,\mu,\nu$, whose activation $\varphi$ is $\kappa$-Lipschitz and vanishes at zero ([[Activation is Lipschitz and vanishes at zero]]), and whose token embeddings satisfy $\lVert\xi_t\rVert_2\le\varrho$ ([[Token embeddings have bounded norm]]). Suppose the sample size satisfies $n>d$ and $n>\log(2d)$ ([[Sample size exceeds embedding dimension and its logarithm]]). Then the [[Rademacher complexity (definition)|Rademacher complexity]] of its scalar function class $\mathcal F_{\mathrm{single}}$ on $n$ examples is at most

$$\operatorname{Rad}_n(\mathcal F_{\mathrm{single}})\le O\!\left(\varpi\psi\kappa\mu\left(\frac{\varrho^3\rho}{\sqrt n}\left(1+\log\left(\frac{\sqrt n}{\varrho^2\rho}\right)\right)+\varrho\sqrt{\frac{\log(2d)}{n}}\right)\right),$$

where $\rho:=\nu\sqrt{2\log(2d^2+1)}$.

```quote
#### Corollary 4.1.1 .

Let us have the requirements needed for Theorem 4.1 along with $\left\lVert x\right\rVert_{2}\leq B_{x}$ and $\left\lVert W_{QK}\right\rVert_{1,1}\leq B_{W_{QK}}$ Let

$$B=B_{w}B_{W_{c}}L_{\sigma}B_{W_{v}}$$

and let

$$\alpha=B_{W_{QK}}\sqrt{2\log(2d^{2}+1)}$$

Then we have our Transformer Rademacher complexity being less than

$\displaystyle O\left(B\left(\frac{B_{x}^{3}\alpha}{\sqrt{m}}\left(1+\ln\left(\frac{\sqrt{m}}{B_{x}^{2}\alpha}\right)\right)+B_{x}\sqrt{\frac{\ln(2d)}{m}}\right)\right)$
```

> [!notation]
> - $\mathcal F_{\mathrm{single}}$ — the class of scalar-output single-layer Transformer functions satisfying the stated norm and activation conditions.
> - $\rho$ — the dimension-dependent factor $\nu\sqrt{2\log(2d^2+1)}$ of the source; the source writes it `\alpha`.

## Proof

The source proves Theorem 4.1 in Appendix C by peeling off the readout vector and output matrix with their norm bounds, applying the Rademacher contraction inequality to the Lipschitz activation and using $\varphi(0)=0$ to keep the class symmetric, and then bounding the remaining attention score class by a covering-number argument and Dudley's entropy integral. Corollary 4.1.1 substitutes the linear covering-number bound of Lemma 3.6 for a $(1,1)$-bounded query-key matrix into that theorem, replaces the sample size by $n$ and simplifies the resulting expression.

## Remarks

- The source writes the sample size as $m$, the input bound as $B_x$ and the factor called $\rho$ here as `\alpha`; this note uses $n$ and $\varrho$ to match the wiki's notation and writes $\rho$ for the factor. The source's hidden dimension $k$ does not appear in the bound because, in the proof, only the query-key matrix needs to be covered; the dependence is on the embedding dimension $d$ and the sample size $n$.
- The bound has no dependence on the sequence length $T$: it holds for every sequence length because the covering number of Lemma 3.6 bounds a linear map on any number of sample points by its values on the scaled standard basis, which has size $d$. The proof uses the sample-size condition $n>d$ and $n>\log(2d)$ to choose the scale in Dudley's entropy integral.
- The result bounds the Rademacher complexity of the class of single-layer Transformers under the norm restrictions; it is not by itself a statement about the generalization of a particular trained Transformer, and the source combines such bounds with standard Rademacher generalization bounds elsewhere in the paper.

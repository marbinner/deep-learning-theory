---
type: result
summary: If a scalar function class is bounded and its log covering number on every sample is at most a constant over epsilon squared, then with high probability every function in the class has risk close to empirical risk uniformly.
rigor: proved
kind: lemma
provenance: published
source: "[[edelman2022inductive]]"
locator: "Lemma A.5"
assumes: ["[[Training set drawn independently from the data distribution]]", "[[Loss is bounded and Lipschitz in its prediction]]", "[[Function class has a bounded range and quadratic log covering number]]"]
independent-of: [target, initialization, algorithm, regime]
about: ["[[Generalization bounds for transformers]]"]
uses: ["[[Generalization gap (definition)]]"]
quantity: ["[[Generalization gap (definition)]]"]
models: []
architectures: []
review: draft
---

Let $\mathcal F$ be a class of scalar functions satisfying [[Function class has a bounded range and quadratic log covering number|the bounded-range and quadratic log-covering-number condition]] with constants $A$ and $C_{\mathcal F}$, and let the loss be $D_\ell$-bounded and $M_\ell$-Lipschitz in its prediction ([[Loss is bounded and Lipschitz in its prediction]]). Let $n$ training examples be drawn independently from a distribution $\mathcal D$ over $\mathcal X\times\mathbb R$ ([[Training set drawn independently from the data distribution]]). Then for every $\delta>0$, with probability at least $1-\delta$ over the sample, simultaneously for all $f\in\mathcal F$,

$$|R(f)-\hat R(f)|\le 4cM_\ell\sqrt{\frac{C_{\mathcal F}}{n}}\left(1+\log\left(A\sqrt{n/C_{\mathcal F}}\right)\right)+2D_\ell\sqrt{\frac{\log(1/\delta)}{2n}},$$

for a constant $c>0$.

```quote
#### Lemma A.5 (Lemma 2.2 (restated)) .

Consider a function class $\mathcal{F}$ such that $|f|\leq A$ for all $f\in\mathcal{F}$ and $\log\mathcal{N}_{\infty}(\mathcal{F};\varepsilon;x^{(1)},\dots,x^{(m)})\leq C_{\mathcal{F}}/{\varepsilon}^{2}$ for all $x^{(1)},\ldots,x^{(m)}\in\mathcal{X}^{m}$. Then for any $\delta>0$, with probability at least $1-\delta$, simultaneously for all $f\in\mathcal{F}$,

$$\left|\mathsf{risk}(f;\mathcal{D})-\widehat{\mathsf{risk}}\left(f;(x^{(i)},y^{(i)})_{i=1}^{m}\right)\right|\leq 4cL\sqrt{\frac{C_{\mathcal{F}}}{m}}\left(1+\log\left(A\sqrt{m/C_{\mathcal{F}}}\right)\right)+2b\sqrt{\frac{\log(1/\delta)}{2m}},$$

for some constant $c>0$.
```

> [!notation]
> - $c$ — the constant in the covering-number bound on the empirical Rademacher complexity; the source writes it $c$.
> - $\delta$ — the probability with which the bound may fail.

## Proof

The source combines Theorem A.4, Bartlett and Mendelson's uniform bound in terms of the empirical Rademacher complexity and a union-bound term, with Corollary A.3, which bounds the empirical Rademacher complexity of a scalar class with $|f|\le A$ and log covering number at most $C_{\mathcal F}/\varepsilon^2$ by $c\sqrt{C_{\mathcal F}/n}\,(1+\log(A\sqrt{n/C_{\mathcal F}}))$. Substituting this bound into Theorem A.4 with the loss's bound $D_\ell$ and Lipschitz constant $M_\ell$ gives the displayed inequality.

## Remarks

- The source writes sample size $m$ and risk symbols `\mathsf{risk}` and `\widehat{\mathsf{risk}}`; this note writes $n$, $R$ and $\hat R$ as the wiki's notation does. The constant $c$ is the same one in Corollary A.3 and Lemma A.5 and is not specified.
- The bound is uniform over the class $\mathcal F$ and holds with the stated probability over the i.i.d. draw of the sample. It is the step that turns the transformer covering-number bounds of this page into uniform generalization bounds for bounded Lipschitz losses.
- The class condition is on the range and the log covering number of the class; the loss condition is on the loss only, and no architecture, training algorithm, initialization or target class is named.

---
type: result
summary: "In the two-level Gaussian model, the distractor log-partition function converges to an explicit free energy, and the planted item is retrieved when its score advantage exceeds the free energy over the inverse temperature."
rigor: proved
kind: theorem
provenance: published
source: "[[park2026multiplicity]]"
locator: "Theorem 1"
assumes: ["[[Gaussian distractor scores in supplied clusters]]", "[[Ordinary softmax over the supplied tokens]]"]
independent-of: [target, architecture, initialization, objective]
uses: ["[[Scaled dot-product attention]]"]
architectures: ["[[Transformers]]"]
review: draft
---

Under [[Gaussian distractor scores in supplied clusters|Gaussian distractor scores in supplied clusters]] with [[Ordinary softmax over the supplied tokens|ordinary softmax]] at fixed inverse temperature $\beta$, the normalized distractor log-partition function $\mathrm{L}_{d}(\beta)=d^{-1}\log\mathcal{Z}_{d}(\beta)$ converges to the two-level free energy

$$F(\beta)=\begin{cases}\mathrm{f}(\beta;\alpha,1),&\rho\leq\alpha_{1}/\alpha,\\
\mathrm{f}(\beta;\alpha_{1},\rho)+\mathrm{f}(\beta;\alpha_{2},1-\rho),&\rho>\alpha_{1}/\alpha,\end{cases}$$

in probability and in $L^{1}$. The planted item is then retrieved, $A_{\star}\xrightarrow{\mathbb{P}}1$, exactly when $s>F(\beta)/\beta$, and it fails, $A_{\star}\xrightarrow{\mathbb{P}}0$, when $s<F(\beta)/\beta$: the surface $\beta s=F(\beta)$ is the sharp retrieval threshold of [[Scaled dot-product attention|softmax attention]].

```quote
#### Theorem 1 (Classical two-level free energy, specialized) .

For fixed $\beta>0$, define

(5)

$$F(\beta)=\begin{cases}f(\beta;\alpha,1),&\rho\leq\alpha_{1}/\alpha,\\
f(\beta;\alpha_{1},\rho)+f(\beta;\alpha_{2},1-\rho),&\rho>\alpha_{1}/\alpha.\end{cases}$$

Then the normalized distractor log-partition function $L_{d}(\beta)=d^{-1}\log\mathcal{Z}_{d}(\beta)$ converges to $F(\beta)$ in probability and in $L^{1}$. [...] Consequently, if $X_{*}/d\xrightarrow{\mathbb{P}}s\in\mathbb{R}$, then $A_{*}\xrightarrow{\mathbb{P}}1$ when $s>F(\beta)/\beta$ and $A_{*}\xrightarrow{\mathbb{P}}0$ when $s<F(\beta)/\beta$.
```

> [!notation]
> - $F$ — the two-level free energy of the distractors: the limit of the normalized distractor log-partition function $d^{-1}\log\mathcal{Z}_{d}(\beta)$.
> - $\mathrm{L}_{d}$ — the normalized distractor log-partition function $d^{-1}\log\mathcal{Z}_{d}(\beta)$. The source writes it `L_{d}`, which this wiki reserves for the depth, so the note writes it upright.
> - $\mathrm{f}$ — the one-level free energy of variance $vd$: $\mathrm{f}(\beta; a, v) = a+\beta^{2}v/2$ for $\beta\leq\sqrt{2a/v}$ and $\beta\sqrt{2av}$ above it, as a function of the inverse temperature $\beta$. The source writes it `f`, which this wiki reserves for the output of the model, so the note writes it upright.
> - $v$ — the variance parameter of the one-level free energy $\mathrm{f}$.

## Proof

The source proves it in Appendix A ("Proof of Theorem 1"), by solving the strictly concave bin-counting optimization that defines $F$, with the Gaussian comparison lemma applied at variance $v_{1}=\rho$ and $v_{2}=1-\rho$; the free energy and concentration transitions come from the classical random energy model calculations, and the source provides self-contained proofs.

## Remarks

- The dichotomy deliberately excludes the surface $\beta s=F(\beta)$: the first-order limit alone does not determine its behavior (Section 3).
- The statement is the ordinary-softmax baseline of [[park2026multiplicity]]; [[Count correction cannot lower the retrieval threshold below the square root of twice the cluster growth rate]] and [[Averaging the scores within a cluster lowers the retrieval threshold below the count-correction threshold]] compare the two corrections against it.
- $F$ splits into the two branches at $\rho=\alpha_{1}/\alpha$: below it the parent constraint imposes no further restriction and the free energy matches that of an i.i.d. random energy model with the same marginal variance; above it, parent and child freezing occur separately (Section 3).
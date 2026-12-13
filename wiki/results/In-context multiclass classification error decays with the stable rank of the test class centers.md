---
type: result
summary: For a linear self-attention model of multiclass in-context classification, the probability that the max-margin classifier ranks a wrong class above the true one on a balanced test task decays with the stable rank of the test spectrum.
rigor: proved
kind: theorem
provenance: published
source: "[[yoon2026transformers]]"
locator: "Theorem 3.1"
assumes: ["[[Realizable multiclass in-context tasks]]", "[[Multiplier-matching vector for the max-margin problem]]", "[[One self-attention layer with a fixed linear head]]", "[[Balanced class sizes]]"]
independent-of: ["initialization", "regime"]
uses: ["[[Cross-entropy loss]]", "[[Spectral in-context classification task]]", "[[Stable rank of a matrix]]", "[[Maximum-margin classifier]]"]
shows: ["[[In-context learning]]"]
models: ["[[Linear attention model]]"]
architectures: ["[[Transformers]]"]
review: draft
---

Train [[One self-attention layer with a fixed linear head|one self-attention layer with a fixed linear head]] on $\mathrm{N}$ [[Spectral in-context classification task|multiclass in-context classification tasks]] with [[Balanced class sizes|balanced]] prompts, drawn from the training spectrum $\mathrm{P}$, by [[Gradient descent (definition)|gradient descent]] with a small step, under the source's Assumptions 2.2, 2.3, 2.4 and B.2 (a [[Multiplier-matching vector for the max-margin problem|multiplier-matching vector]] among them; [[Realizable multiclass in-context tasks|realizability]], which Assumption B.1 states, holds with high probability under these, so the statement is read under it too). The trained matrix converges in direction to the [[Maximum-margin classifier|max-margin solution]] $A$ ([[Gradient descent on multiclass in-context classification converges in direction to the max-margin solution]]). Then, with probability at least $1 - 6\delta$, when a new test task is drawn from the test spectrum $\mathrm{L}$ with a balanced prompt, the probability that the classifier scores a fixed wrong class $k$ above the true class $k^\star$ obeys

$$\mathbb{P}\big(\hat{\mu}_k^\top A w^{(\mathrm{q})} > \hat{\mu}_{k^\star}^\top A w^{(\mathrm{q})}\big) \le \mathrm{C} \exp\Big(-\mathrm{c}\big(\tfrac{d\,\mathrm{sr}(\mathrm{L})}{\mathrm{Q}^2 K} \wedge \tfrac{\sqrt{d}}{\mathrm{Q}} \wedge \mathrm{sr}(\mathrm{L})\big)\cdot\tfrac{\mathrm{sr}(\mathrm{L})}{K}\Big) + 6 \exp\Big(-\mathrm{c}\big(\tfrac{\lambda_1\,\mathrm{sr}(\mathrm{L})}{\mathrm{Q} K} \wedge \sqrt{\tfrac{s\lVert \mathrm{L} \rVert_{\mathrm{F}}^4}{d\mathrm{Q}^2 K^2}}\big)\Big),$$

where $\mathrm{sr}(\mathrm{L})$ is the [[Stable rank of a matrix|stable rank]] of the test spectrum, $\lambda_1$ its largest singular value, $s$ the number of test examples per class, $d$ the input dimension, $K$ the number of classes, and

$$\mathrm{Q} = O\big(\tfrac{d}{\mathrm{N}} \vee \log^2(\mathrm{N}^2 K^2 / \delta)\big)$$

for absolute constants $\mathrm{C}$ and $\mathrm{c}$. The first term is the spectral geometry of the test class centers: it decays as the stable rank of the test spectrum grows; the second is the signal strength and the number of in-context examples per class.

```quote
The max-margin solution $\bm{W}$ satisfies the following with probability at least $1-6\delta$: when sampling a new task with a balanced prompt $(\bm{x}^{(j)},\bm{y}^{(j)})_{j=1}^{M+1}\sim\mathcal{D}\left(\bm{\Lambda},\{S\}^{K},k^{\star}\right)$, we have [...] $\displaystyle\quad\mathbb{P}\left(\hat{\bm{\mu}}_{k}^{\top}\bm{W}\bm{x}^{(M+1)}>\hat{\bm{\mu}}_{k^{\star}}^{\top}\bm{W}\bm{x}^{(M+1)}\right)$ $\displaystyle\leq C\exp\left(-c\left(\frac{d\sr(\bm{\Lambda})}{\xi^{2}K}\wedge\frac{\sqrt{d}}{\xi}\wedge\sr(\bm{\Lambda})\right)\cdot\frac{\sr(\bm{\Lambda})}{K}\right)+6\exp\left(-c\left(\frac{\lambda_{1}\sr(\bm{\Lambda})}{\xi K}\wedge\sqrt{\frac{S\|\bm{\Lambda}\|_{F}^{4}}{d\xi^{2}K^{2}}}\right)\right)$ for some $C,c>0$, where $\xi=O(\frac{d}{B}\vee\log^{2}\left(B^{2}K^{2}/\delta\right))$. Specifically, the theorem provides an upper bound on the probability of misclassifying the label as a fixed class $k$. [...] The two terms in the bound capture different aspects of the test task. The first reflects the spectral geometry of the test class centers, while the second depends on the signal strength and the number of in-context examples per class.
```

> [!notation]
> - $\mathrm{L}$ — the spectrum of the class centers of the test task, $\mathrm{P}$ the spectrum of the training tasks; $\lambda_1$ — its largest singular value.
> - $\mathrm{sr}$ — the [[Stable rank of a matrix|stable rank]].
> - $\mathrm{N}$ — the number of training tasks.
> - $\mathrm{Q}$ — the quantity of the bound below, which the source writes `\xi`.
> - $\mathrm{C}$ and $\mathrm{c}$ — absolute constants of the bound.
> - $\hat{\mu}_k$ — the signal vector of class $k$ in the test task; $w^{(\mathrm{q})}$ — the query input of the test task; the source writes it `${\bm{x}^{(M+1)}}$; `x` names an input in the wiki, so the query input here is $w^{(\mathrm{q})}$.
> - $s$ — the number of test examples per class in the balanced prompt; the source writes it `S`.
> - $\mathrm{n}$ — the total number of test examples; the source writes it `M`.
> - $\delta$ — the confidence parameter of the bound; $\lVert \cdot \rVert_{\mathrm{F}}$ — the Frobenius norm; $p \wedge q$ — the smaller of $p$ and $q$.
> - $\mathrm{Tr}$ — the trace of a matrix; $A$ — the trained key-query matrix, whose trace over its Frobenius norm the proof bounds from below.

## Proof

The source proves it in Appendix E: it bounds the probability that the estimated signal vector of a wrong class scores the query above that of the true class, by a concentration argument on the Gaussian inputs (Appendix C) and the trace-to-Frobenius ratio $\mathrm{Tr}(A)/\lVert A \rVert_{\mathrm{F}} = \Omega(\sqrt{d}\,\mathrm{Q}^{-1})$ that Appendix D bounds, and then reads the bound off the stable rank of the test spectrum.

## Remarks

- The source writes the test spectrum `\Lambda`, the training spectrum `\Sigma`, the stable rank `\sr`, the quantity `\xi`, the per-class count `S`, the total count `M` and the number of training tasks `B`, and it writes the trained matrix `W` and the query input `${\bm{x}^{(M+1)}}`; the statement here writes $\mathrm{L}$, $\mathrm{P}$, $\mathrm{sr}$, $\mathrm{Q}$, $s$, $\mathrm{n}$, $\mathrm{N}$, $A$ and $w^{(\mathrm{q})}$, because `\Sigma`, `B` and `S` are taken or misleading elsewhere in the wiki, `$W$` names a weight matrix, `$u$` the fixed linear head and `x` names an input.
- The bound holds for one wrong class $k$; a union bound over the $K-1$ wrong classes multiplies the probability by $K$, which the source notes is only an additive $\log K$ term in the exponent and does not change the scaling of the sample complexity.
- The stable rank enters the exponent through $\mathrm{sr}(\mathrm{L})/K$: the larger the stable rank of the test spectrum — the more isotropic the class centers — the faster the error decays. The result says nothing about what happens when the test spectrum is anisotropic in the sense of a small stable rank, except that the bound weakens.
- Under the data assumptions of the source, the training spectrum has $\mathrm{sr}(\mathrm{P}) = \Theta(K)$; the test spectrum may be more anisotropic, which is what [[In-context sample complexity of multiclass classification is near optimal per label]] turns into a threshold on $\mathrm{sr}(\mathrm{L})$.
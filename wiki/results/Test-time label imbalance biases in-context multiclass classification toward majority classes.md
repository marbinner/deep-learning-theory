---
type: result
summary: Under test-time label imbalance, the error bound of a linear self-attention model of in-context multiclass classification toward a majority class grows with an imbalance factor that enters multiplicatively with the stable rank.
rigor: proved
kind: theorem
provenance: published
source: "[[yoon2026transformers]]"
locator: "Theorem 3.3"
assumes: ["[[Realizable multiclass in-context tasks]]", "[[Multiplier-matching vector for the max-margin problem]]", "[[One self-attention layer with a fixed linear head]]"]
independent-of: ["initialization", "regime"]
uses: ["[[Cross-entropy loss]]", "[[Spectral in-context classification task]]", "[[Stable rank of a matrix]]", "[[Maximum-margin classifier]]"]
shows: ["[[In-context learning]]"]
models: ["[[Linear attention model]]"]
architectures: ["[[Transformers]]"]
review: draft
---

Train [[One self-attention layer with a fixed linear head|one self-attention layer with a fixed linear head]] on $\mathrm{N}$ [[Spectral in-context classification task|multiclass in-context classification tasks]] with [[Balanced class sizes|balanced]] prompts, under the conditions of [[In-context multiclass classification error decays with the stable rank of the test class centers|Theorem 3.1 of [[yoon2026transformers]]]]. The trained matrix converges in direction to the [[Maximum-margin classifier|max-margin solution]] $A$ ([[Gradient descent on multiclass in-context classification converges in direction to the max-margin solution]]). Now sample a test task with an imbalanced prompt, in which class $k$ has $s_k$ examples and the true class $k^\star$ has $s_{k^\star}$. Then, with probability at least $1 - 6\delta$, the probability that the classifier scores a fixed class $k$ above the true class obeys

$$\mathbb{P}\big(\hat{\mu}_k^\top A v^{(\mathrm{q})} > \hat{\mu}_{k^\star}^\top A v^{(\mathrm{q})}\big) \le \mathrm{C} \exp\Big(-\mathrm{c}\big(\tfrac{d\,\psi_{k,k^\star}\,\mathrm{sr}(\mathrm{L})}{\mathrm{Q}^2 K} \wedge \tfrac{\sqrt{d}}{\mathrm{Q}} \wedge \psi_{k,k^\star}\,\mathrm{sr}(\mathrm{L})\big)\cdot\tfrac{\psi_{k,k^\star}\,\mathrm{sr}(\mathrm{L})}{K}\Big) + 6 \exp\Big(-\mathrm{c}\big(\tfrac{\lambda_1\,\psi_{k,k^\star}\,\mathrm{sr}(\mathrm{L})}{\mathrm{Q} K} \wedge \tfrac{s_{k^\star}}{\sqrt{s_k + s_{k^\star}}} \cdot \tfrac{\lVert \mathrm{L} \rVert_{\mathrm{F}}^2}{\sqrt{d}\,\mathrm{Q} K}\big)\Big),$$

where $\mathrm{sr}(\mathrm{L})$ is the [[Stable rank of a matrix|stable rank]] of the test spectrum, $\mathrm{Q}$ and $\lambda_1$ are as in [[In-context multiclass classification error decays with the stable rank of the test class centers|Theorem 3.1]], and the **imbalance factor** is

$$\psi_{k,k^\star} = \frac{s_{k^\star}}{\sqrt{s_k^2 + s_{k^\star}^2}} .$$

When class $k$ is the majority class, $\psi_{k,k^\star}$ is small and the upper bound larger: the bound on the probability of misclassifying the label as class $k$ grows, which is majority-label bias in the bound. The factor enters multiplicatively with the stable rank: a large stable rank counteracts a small imbalance factor, so robustness to majority-label bias improves as the stable rank increases.

```quote
The max-margin solution $\bm{W}$ satisfies the following with probability at least $1-6\delta$: when sampling a new task with an imbalanced prompt [...] we have $\displaystyle\quad\mathbb{P}\left(\hat{\bm{\mu}}_{k}^{\top}\bm{W}\bm{x}^{(M+1)}>\hat{\bm{\mu}}_{k^{\star}}^{\top}\bm{W}\bm{x}^{(M+1)}\right)$ $\displaystyle\leq C\exp\left(-c\left(\tfrac{d\psi_{k,k^{\star}}\sr(\bm{\Lambda})}{\xi^{2}K}\wedge\tfrac{\sqrt{d}}{\xi}\wedge\psi_{k,k^{\star}}\sr(\bm{\Lambda})\right)\cdot\tfrac{\psi_{k,k^{\star}}\sr(\bm{\Lambda})}{K}\right)$ $\displaystyle\quad+6\exp\left(-c\left(\tfrac{\lambda_{1}\psi_{k,k^{\star}}\sr(\bm{\Lambda})}{\xi K}\wedge\tfrac{S_{k^{\star}}}{\sqrt{S_{k}+S_{k^{\star}}}}\cdot\tfrac{\|\bm{\Lambda}\|_{F}^{2}}{\sqrt{d}\xi K}\right)\right)$ for some $C,c>0$, where $\xi=O(\frac{d}{B}\vee\log^{2}\left(B^{2}K^{2}/\delta\right))$, $\psi_{k,k^{\star}}:=S_{k^{\star}}/\sqrt{S_{k}^{2}+S_{k^{\star}}^{2}}$. [...] When class $k$ is the majority class, $\psi_{k,k^{\star}}$ becomes small, which makes the upper bound larger. [...] Importantly, this imbalance factor $\psi_{k,k^{\star}}$ interacts multiplicatively with the stable rank $\sr(\bm{\Lambda})$. While a small $\psi_{k,k^{\star}}$ reflects an adversarial label distribution, a large stable rank counteracts this effect.
```

> [!notation]
> - $\psi_{k,k^\star}$ — the imbalance factor of the pair of classes $k$ and $k^\star$; $s_k$ — the number of test examples of class $k$ in the imbalanced prompt, $s_{k^\star}$ the number of the true class; the source writes them `S_k` and `S_{k^{\star}}`.
> - $\mathrm{sr}$ — the [[Stable rank of a matrix|stable rank]] of the test spectrum $\mathrm{L}$; $\lambda_1$ — its largest singular value; $\lVert \mathrm{L} \rVert_{\mathrm{F}}$ — its Frobenius norm.
> - $\mathrm{Q}$ — the quantity of [[In-context multiclass classification error decays with the stable rank of the test class centers|Theorem 3.1]]; $\mathrm{C}$ and $\mathrm{c}$ — absolute constants; $\delta$ — the confidence parameter.
> - $v^{(\mathrm{q})}$ — the query input of the test task; the source writes the query input with `x` and the total count with `M`; $\hat{\mu}_k$ — the signal vector of class $k$ in the test task; $A$ — the trained key-query matrix; $\mathrm{N}$ — the number of training tasks.

## Proof

The source proves it in Appendix F, as for [[In-context multiclass classification error decays with the stable rank of the test class centers|Theorem 3.1]], with the class counts of the imbalanced prompt entering the concentration bounds of the signal vectors.

## Remarks

- The source writes the imbalance factor `\psi_{k,k^{\star}}`, the class counts `S_k` and the query input `${\bm{x}^{(M+1)}}$`; the statement here writes $\psi_{k,k^\star}$, $s_k$ and $v^{(\mathrm{q})}$, because `S` and `x` are taken or misleading elsewhere in the wiki, and `$w$` names a weight vector.
- The bound is on the probability of misclassifying a query as class $k$; the source reads its growth under majority $k$ as majority-label bias in the bound, and does not claim the bias itself as a theorem.
- The stable rank is a geometric buffer against imbalance: under severe imbalance, a sufficiently large stable rank preserves a meaningful guarantee. The source offers this as a geometric explanation of the observed robustness of larger models to majority-label bias (Gupta et al., 2023), which has no note here.
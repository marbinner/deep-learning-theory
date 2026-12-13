---
type: assumption
summary: The input has independent, mean-zero, unit-variance coordinates with a bounded absolute value; the results extend to sub-Gaussian and to heavy-tailed coordinates with moments above order four.
axis: data
source: "[[young2026when]]"
locator: "Assumption 1"
models: ["[[Single-index models]]"]
review: draft
---

The input $x = (x_1, \dots, x_d)$ has independent components with $\mathbb{E} x_i = 0$, $\mathbb{E} x_i^2 = 1$, and $\lvert x_i \rvert \le x_{\max}$ almost surely for a constant $x_{\max}$ that does not depend on $d$.

```quote
$x=(x_{1},\dots,x_{d})$ has independent components with $\mathbb{E}x_{i}=0$, $\mathbb{E}x_{i}^{2}=1$, and $|x_{i}|\leq K$ almost surely. Write $\kappa_{3}^{(i)}=\mathbb{E}x_{i}^{3}$ and $\beta_{p}=\max_{i}\mathbb{E}|x_{i}|^{p}$.

Boundedness is used only for concentration along the trajectory, and the results extend to sub-Gaussian and heavy-tailed components with $p>4$ moments (Propositions H.2 and H.3).
```

> [!notation]
> - $x_{\max}$ — the almost-sure bound on the size of one coordinate of the input.
> - $\kappa_{3}^{(i)}$ — the third moment of the $i$-th coordinate of the input, $\mathbb{E} x_i^3$; its vanishing says the coordinate law is symmetric.
> - $\beta_p$ — the largest $p$-th absolute moment among the coordinates, $\max_i \mathbb{E}|x_i|^p$.

## Remarks

- The boundedness is used only for concentration along the training trajectory; the source extends its results to sub-Gaussian coordinates and to heavy-tailed coordinates with moments of order $p > 4$ (Propositions H.2 and H.3), and the population lemmas need only moments (Assumption 1 and the sentence after it).
- This is the assumption on the input of the source of the single-neuron results on this page. It is weaker than [[Isotropic Gaussian covariates]], which fixes the law of every coordinate to the standard normal, and it does not require the coordinates to be identically distributed.
- The source writes the bound as `K` and the moment symbols as `$\kappa_{3}^{(i)}$` and `$\beta_{p}$`; this wiki writes the bound $x_{\max}$, because $K$ names a kernel here, and keeps the other two symbols, with the maximum over the coordinates that the source's $\beta_{p}$ takes.
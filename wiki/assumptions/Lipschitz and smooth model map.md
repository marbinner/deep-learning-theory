---
type: assumption
aliases: [Lipschitz and smooth system, Smooth model map]
summary: The map from the parameters to the outputs of the model on the training inputs is Lipschitz, and its first-order Taylor remainder is bounded by a quadratic.
axis: architecture
source: "[[liu2022loss]]"
locator: "Section 2, Definitions 1 and 2"
review: draft
---

The map $F$ from the parameters to the outputs of the model on the $n$ training inputs is **Lipschitz** with constant $\mathrm{Lip}(F)$ and **smooth** with constant $\beta$: for all parameters $\theta$ and $\theta'$,

$$\lVert F(\theta) - F(\theta') \rVert \le \mathrm{Lip}(F) \, \lVert \theta - \theta' \rVert ,$$

$$\bigl\lVert F(\theta) - F(\theta') - DF(\theta')(\theta - \theta') \bigr\rVert \le \frac{\beta}{2} \, \lVert \theta - \theta' \rVert^2 .$$

```quote
Map ${\mathcal{F}}:\mathbb{R}^{m}\to\mathbb{R}^{n}$ is $L_{\mathcal{F}}$-Lipschitz continuous, if $$\|{\mathcal{F}}({\mathbf{w}})-{\mathcal{F}}({\mathbf{v}})\|\leq L_{\mathcal{F}}\|{\mathbf{w}}-{\mathbf{v}}\|,\quad\forall{\mathbf{w}},{\mathbf{v}}\in\mathbb{R}^{m}.$$ [...] Map ${\mathcal{F}}:\mathbb{R}^{m}\to\mathbb{R}^{n}$ is $\beta_{\mathcal{F}}$-smooth, if $$\|{\mathcal{F}}({\mathbf{w}})-{\mathcal{F}}({\mathbf{v}})-D{\mathcal{F}}({\mathbf{v}})({\mathbf{w}}-{\mathbf{v}})\|_{2}\leq\frac{\beta_{\mathcal{F}}}{2}\|{\mathbf{w}}-{\mathbf{v}}\|^{2},\quad\forall{\mathbf{w}},{\mathbf{v}}\in\mathbb{R}^{m}.$$
```

> [!notation]
> - $F$ — the vector of the outputs of the model on the $n$ training inputs, as a function of the parameters.
> - $\mathrm{Lip}(F)$ — the Lipschitz constant of the map $F$.
> - $\beta$ — the smoothness constant of the map $F$: the bound on its first-order Taylor remainder.
> - $DF(\theta)$ — the differential of $F$ at the parameters $\theta$.

## Remarks

- The source writes the map as `F` in calligraphic type, its constants as `L_F` and `β_F`, and the parameters as `w`; the wiki writes $F$, $\mathrm{Lip}(F)$, $\beta$ and $\theta$. The wiki's $L$ is the depth of a network, so the Lipschitz constant is written out.
- The two conditions are on the map from parameters to outputs, not on the training objective. For the squared loss the source bounds the Lipschitz constant of the gradient of the objective by the square of $\mathrm{Lip}(F)$ plus $\beta$ times the norm of the residual, in its Proposition 5.
- For a twice differentiable map the smoothness bounds the norm of the second derivative.
- [[liu2022loss]] assume the condition on the ball that the optimization path visits, not on the whole parameter space.

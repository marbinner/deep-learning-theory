---
type: definition
kind: procedure
summary: An incremental gradient method for a finite sum that stores one past gradient per example and uses it as a control variate in a randomly drawn single-example update.
axis: algorithm
source: "[[defazio2014saga]]"
locator: "Section 2 and Section 3, Eq. (5)"
review: draft
---

**SAGA** minimizes a finite sum $\mathcal{L}(\theta) = \frac{1}{n}\sum_{i=1}^{n} \ell_i(\theta)$. It keeps a stored gradient $\nabla_\theta \ell_i(\psi_i)$ for every example $i$, where $\psi_i$ is the point at which that gradient was last evaluated (initially $\psi_i = \theta_0$); the points $\psi_i$ themselves are not stored. At step $t$ it draws an index $j$ uniformly from $\lbrace1,\dots,n\rbrace$, updates

$$\theta_t = \theta_{t-1} - \eta \Bigl[ \nabla_\theta \ell_j(\theta_{t-1}) - \nabla_\theta \ell_j(\psi_{j,t-1}) + \frac{1}{n}\sum_{i=1}^{n} \nabla_\theta \ell_i(\psi_{i,t-1}) \Bigr],$$

and replaces the stored gradient of example $j$ by $\nabla_\theta \ell_j(\theta_{t-1})$ (equivalently, records $\psi_{j,t}=\theta_{t-1}$), keeping every other stored gradient unchanged, where $\eta$ is the step size. In the composite version of the source a proximal step of a convex regulariser replaces the plain update.

```quote
Both SAGA and SAG can be derived from such a variance reduction viewpoint: here $X$ is the SGD direction sample $f_{j}^{\prime}(x^{k})$, whereas $Y$ is a past stored gradient $f_{j}^{\prime}(\phi_{j}^{k})$. SAG is obtained by using $\alpha=1/n$ (update rewritten in our notation in (4)), whereas SAGA is the unbiased version with $\alpha=1$ (see (5) below). For the same $\phi$’s, the variance of the SAG update is $1/n^{2}$ times the one of SAGA, but at the expense of having a non-zero bias.

[...]

$\displaystyle\textrm{(SAGA)}\qquad x^{k+1}$
$\displaystyle=x^{k}-\gamma\left[f_{j}^{\prime}(x^{k})-f_{j}^{\prime}(\phi_{j}^{k})+\frac{1}{n}\sum^{n}_{i=1}f_{i}^{\prime}(\phi_{i}^{k})\right],$
```

> [!notation]
> - $\psi_i$ — the point at which the stored gradient of example $i$ was last evaluated; the point itself is not stored.

## Remarks

- The source writes the parameters as `x`, the step size as `\gamma`, the per-example loss as `f_i` and the point corresponding to a stored gradient as `\phi_i`; the wiki writes $\theta$, $\eta$, $\ell_i$ and $\psi_i$. The source indexes steps by $k$ and stores the table after the step; the update above uses the table at the start of the step so that the stored gradient of $j$ enters both terms, and it notes that the point itself is not explicitly stored.
- The update is unbiased for the gradient of $\mathcal{L}$, because the expected value of the stored-gradient difference over $j$ is zero. The source notes that SVRG does not need to store a table of gradients but a single average gradient, and that for neural networks the storage of gradients is generally more expensive than the additional backpropagations, though this is computer architecture dependent (Section 3).

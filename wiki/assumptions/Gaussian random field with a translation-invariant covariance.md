---
type: assumption
summary: The objective is a centred Gaussian random field on the parameter space whose covariance depends only on the distance between two parameter vectors.
axis: objective
source: "[[bray2007statistics]]"
locator: "Eq. (1) and the paragraph after it"
review: draft
---

The training objective $\mathcal{L}$ is not a fixed function but a draw from a centred Gaussian field on a volume of the $p$-dimensional parameter space, whose covariance depends only on the distance between two parameter vectors,

$$\mathbb{E}\bigl[\mathcal{L}(\theta)\mathcal{L}(\theta')\bigr]=p\,c\!\left(\frac{\lVert\theta-\theta'\rVert^{2}}{2p}\right),$$

for a profile $c$ that is twice differentiable at the origin with $c(0)>0$, $c'(0)<0$ and $c''(0)>0$. The scaling of the covariance by $p$ is what gives the field a limit as the dimension grows.

```quote
We shall consider a Gaussian field $\phi$ defined over volume $V$ of an $N$-dimensional Euclidean space. The field has zero mean and correlation function:

$$\langle\phi({\bf x})\phi({\bf y})\rangle=Nf\left({({\bf x-y})^{2}\over 2N}\right).$$

(1)

This scaling in $N$ ensures the existence of the thermodynamic limit (as $N\to\infty$) of what is known as the toy model, whose statics [7] and dynamics [8] have been studied in the literature.
```

> [!notation]
> - $c$ — the covariance profile of the random field: the correlation of its values at two parameter vectors is $p$ times $c$ of the squared distance over $2p$.

## Remarks

- The source writes the field `\phi`, the dimension `N`, the covariance profile `f` and the volume `V`; this wiki writes the objective $\mathcal{L}$, the number of parameters $p$ and the parameter vectors $\theta$, $\theta'$, and writes the profile $c$. The source's volume is the region of the parameter space; the results below take it to be large.
- The source obtains `f(0)>0`, `f'(0)<0` and `f''(0)>0` from the positivity of the correlation function in Fourier space (the paragraph below Eq. (4)), and uses them to fix the sign of the critical energy. They are part of this condition.
- The field is the whole objective: there are no data, no target, no architecture and no initialization behind it. A statement under this condition is about the typical landscape of the ensemble, not about the loss of a trained network, and it says so where it says it.
- This condition is not the same as [[Random Gaussian error function]], which states only that the objective is drawn from some Gaussian ensemble and names no covariance. The results under this condition use the covariance above and the derivative signs that come with it.

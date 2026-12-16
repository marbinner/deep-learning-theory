---
type: definition
aliases: [Perturbed gradient descent, Noisy gradient descent]
kind: procedure
summary: Gradient descent in which a small random perturbation is added to the parameters whenever the gradient stays small for many steps.
axis: algorithm
source: "[[du2017gradient]]"
locator: "Section 2, Algorithm 1"
review: draft
---

A **perturbed gradient descent** run on the training objective $\mathcal{L}$ from $\theta_0$ with step size $\eta$ takes steps of [[Gradient descent (definition)|gradient descent]] and, whenever the current gradient norm is at most a threshold and more than $s$ steps have passed since the last perturbation, adds a perturbation of radius $r$ drawn uniformly from the ball of that radius around the current iterate and restarts the counter. At a perturbation step the source first replaces $\theta_t$ by $\theta_t + \xi_t$, with $\xi_t$ drawn uniformly from the ball of radius $r$ around $\theta_t$, and then takes the gradient step

$$\theta_{t+1} = \theta_t + \xi_t - \eta \nabla_\theta \mathcal{L}(\theta_t + \xi_t) ;$$

at every other step $\theta_{t+1} = \theta_t - \eta \nabla_\theta \mathcal{L}(\theta_t)$. The four numbers $s$ (the source's `t_thres`), $r$, $\eta$ and the gradient threshold are the algorithm's numerical parameters, and the source sets them from the smoothness constants of $\mathcal{L}$, the accuracy sought and the failure probability. When the accuracy sought is at most the square of the gradient-Lipschitz constant divided by the Hessian-Lipschitz constant, the run finds an approximate [[Critical point|second-order stationary point]] of that accuracy, with probability at least one minus the failure probability, in a number of steps polynomial in the dimension when the smoothness constants are polynomial in the dimension.

```quote
Algorithm 1 Perturbed Gradient Descent (Jin et al., 2017)
1:
Input: $\mathbf{x}^{(0)}$, step size $\eta$, perturbation radius $r$, time interval $t_{\mathrm{thres}}$, gradient threshold $g_{\mathrm{thres}}$.
2:
$t_{\mathrm{noise}}\leftarrow-t_{\mathrm{thres}}-1$.
3:
for $t=1,2,\cdots$ do
4:
if $\left\|\triangledown f\left(x^{t}\right)\right\|_{2}\leq g_{\mathrm{thres}}$ and $t-t_{\mathrm{noise}}>t_{\mathrm{thres}}$ then
5:
$\mathbf{x}^{(t)}\leftarrow\mathbf{x}^{(t)}+\xi^{t}$, $\xi^{t}\sim\mathrm{unif}\left(\mathbb{B}_{0}\left(r\right)\right)$, $t_{\mathrm{noise}}\leftarrow t$,
6:
end if
7:
$\mathbf{x}^{(t+1)}\leftarrow\mathbf{x}^{(t)}-\eta\triangledown f\left(\mathbf{x}^{(t)}\right)$.
8:
end for
```

> [!notation]
> - $\xi_t$ — the perturbation added at step $t$, drawn uniformly from the ball of radius $r$ at a perturbation step.
> - $s$ — the time interval of the source's `t_thres`: the number of steps since the last perturbation after which a small gradient triggers one.
> - $r$ — the radius of the ball the perturbation is drawn from.

## Remarks

- The source calls the algorithm PGD and states it as Algorithm 1, quoting the bound of Jin, Ge, Netrapalli, Kakade and Jordan (2017), which this wiki has not opened and has no note for; the definition on this page is the source's own description of what the algorithm does, and the guarantee is [[du2017gradient]]'s quotation of it, not a result of this wiki.
- The perturbation is what makes the difference between this and [[Gradient descent (definition)|plain gradient descent]] in [[Gradient descent takes exponential time to escape a chain of strict saddles]]: on the function that paper constructs, plain gradient descent needs an increasing number of steps to leave each successive saddle of the chain, so that leaving the whole chain takes exponentially many steps, while the perturbed run needs about the same number at each one, so the whole run is polynomial.
- It is not momentum and not a stochastic gradient: the perturbation is added deliberately, is isotropic, and is not the noise of a minibatch. Whether the perturbation is needed at all is the question [[du2017gradient]] leaves open in its Section 1.
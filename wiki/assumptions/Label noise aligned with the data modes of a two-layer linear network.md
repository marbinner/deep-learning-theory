---
type: assumption
summary: "Every step of gradient descent adds fresh Gaussian noise to the labels that acts on each mode of the data separately, and training is replaced by the stochastic differential equation of these steps."
axis: algorithm
source: "[[chen2023stochastic]]"
locator: "Appendix I.2, assumption A2 and Eq. (40)"
uses: ["[[Label-noise stochastic gradient descent]]", "[[Input-output correlation matrix]]"]
models: ["[[Deep linear network]]"]
review: draft
---

A linear network with two weight matrices is trained by gradient descent with learning rate $\eta$ on the squared loss over the whole training sample. At every step fresh noise is added to the labels. Let $u_\alpha$ and $v_\alpha$ be the output and input singular vectors of the [[Input-output correlation matrix|input-output correlation matrix]] of the data. The noise added to the label of $x_i$ is

$$\sum_\alpha \xi_\alpha\,u_\alpha\,v_{\alpha}^{\top} x_i ,\qquad \xi_\alpha\sim\mathcal{N}(0,\zeta^2)\ \text{independent for every mode and every step.}$$

So each mode of the data has one noise term, common to all examples. For small $\eta$ the steps are replaced by the stochastic differential equation that has their mean and covariance, with time equal to the number of steps times $\eta$.

```quote
We assume the the gradient noise can be decomposed as $Z^{(t)}=\tilde{U}\mathrm{diag}\left(z^{(t)}\right)\tilde{V}^{\intercal}X$ where $z^{(t)}\sim\mathcal{N}(0,\zeta^{2})$. [...] Taking the limit as $\eta\to 0$ we can approximate each of these scalar equations with a two-dimensional nonlinear SDE,
```

> [!notation]
> - $\alpha$ — the index of a mode of the data.
> - $u_\alpha$ — the output singular vector of mode $\alpha$.
> - $v_\alpha$ — the input singular vector of mode $\alpha$.
> - $\xi_\alpha$ — the noise on mode $\alpha$ at one step.
> - $\zeta$ — the standard deviation of the noise on a mode.

## Remarks

- This is not the usual label noise, which is independent from one example to the next. The structure is chosen so that the noise does not couple the modes.
- The noise of the stochastic differential equation has size $\sqrt{\eta}\,\zeta$ and vanishes in the limit $\eta\to0$. The equation is an approximation at a small learning rate that keeps the leading noise term, not a limit.
- [[Label-noise stochastic gradient descent]] is the procedure with independent noise on each label and with batches.

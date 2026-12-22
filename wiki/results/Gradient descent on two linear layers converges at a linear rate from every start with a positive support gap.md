---
type: result
summary: "Below an explicit step size that depends on the start, full-batch gradient descent on a two-layer linear network shrinks the excess loss by a fixed factor at every step, if the support gap is positive at the start."
rigor: proved
kind: theorem
provenance: published
source: "[[zhang2026global]]"
locator: "Theorem 3.6; proof in Appendix C.5"
assumes: ["[[Deep linear network (definition)]]", "[[Smooth loss of the end-to-end matrix with a Polyak-Lojasiewicz inequality]]", "[[Positive support gap of the initial neuron covariance]]", "[[Gradient descent (definition)]]"]
uses: ["[[Gradient descent on two linear layers closes on the neuron covariance at every step size]]", "[[Support gap of the neuron covariance]]"]
models: ["[[Deep linear network]]"]
independent-of: [data, target, regime]
about: ["[[Closure of training on a small state]]", "[[Deep linear network]]"]
review: draft
---

Take a [[deep linear network (definition)|linear network]] with $L = 2$ and a [[Smooth loss of the end-to-end matrix with a Polyak-Lojasiewicz inequality|smooth loss $\mathcal{J}$ of the end-to-end matrix with a Polyak–Łojasiewicz inequality]], with smoothness constant $\beta$ and constant $\kappa$, started with a [[Positive support gap of the initial neuron covariance|positive support gap]] $\operatorname{gap}(\Gamma_0)$ and an excess loss $\Delta_0 = \mathcal{J}(Z_0) - \mathcal{J}^\star > 0$. Set $\omega = 4\sqrt{\Delta_0/\kappa} \, / \operatorname{gap}(\Gamma_0)$. If the learning rate of full-batch [[gradient descent (definition)|gradient descent]] satisfies

$$0 < \eta \le \operatorname{gap}(\Gamma_0) \, \mathrm{e}^{-2\omega} \min\left\{ \frac{1}{4 \lVert \Gamma_0 \rVert \sqrt{\beta\Delta_0} + 9\sqrt{2}\, \beta \lVert \Gamma_0 \rVert^2 \mathrm{e}^{2\omega}} , \; \frac{\sqrt{2} - 1}{4\Delta_0} \right\} ,$$

then after every number of steps $t$

$$\mathcal{J}(Z_t) - \mathcal{J}^\star \le \left( 1 - \frac{\kappa \, \eta \operatorname{gap}(\Gamma_0)}{\sqrt{2}} \right)^{t} \Delta_0 ,$$

and the weights converge to a global minimum.

```quote
Under Assumption 1.1, let $\Sigma_{0}:=W_{0}W_{0}^{\top}/n$ satisfy $g(\Sigma_{0})>0$, and suppose $\Delta_{0}>0$. [...] it holds that $\Delta_{k}\leq q^{k}\Delta_{0}$. The factors $W_{k}$ and covariance $\Sigma_{k}$ converge at rate $q^{k/2}$ to limits $W_{\infty}$ and $\Sigma_{\infty}\succeq 0$
```

> [!notation]
> - $\Delta_0$ — the excess of the loss at the start over its infimum.
> - $\omega$ — a number that measures the initial excess loss against the support gap.

## Proof

Appendix C.5 of the source. Gradient descent does not conserve the support gap. The proof bounds how much of it is lost over the whole run by the sum of the squared gradients, which is finite because the loss falls, and the bound on $\eta$ keeps enough of it.

## Remarks

- The bound on the learning rate falls exponentially in $\omega$, so it is very small if the initial loss is large against the gap, as at a small initialization.
- The source divides the covariance by the width and multiplies the learning rate by it. In the weights divided by the square root of the width, the statement is the one above.
- Stochastic gradients are not covered.

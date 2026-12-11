---
type: assumption
summary: During the initial stage of condensation the Taylor expansion of the derivative of the activation holds to some order, with an explicit remainder; with the multiplicity it gives Eq. 7 of the source.
axis: trajectory
source: "[[zhou2021condensation]]"
locator: "Assumption 2"
review: draft
---

The weights of the network start small enough that, throughout the initial stage of condensation, the Taylor expansion of the derivative of the activation function $\varphi$ evaluated at the pre-activation of unit $j$ in layer $k$ holds, with an explicit remainder. Writing $x^{(k-1)}$ for the input to layer $k$ and $W^{(k)}_j$ for the weight vector from layer $k-1$ to unit $j$, the source states the condition as the equality

$$\varphi'\bigl(W^{(k)}_j x^{(k-1)}\bigr) = \varphi'(0) + \dots + \frac{\varphi^{(\nu)}(0)}{(\nu-1)!}\bigl(W^{(k)}_j x^{(k-1)}\bigr)^{\nu-1} + O\bigl((W^{(k)}_j x^{(k-1)})^{\nu}\bigr),$$

where $\nu$ is the order to which the expansion is taken. Together with the [[Multiplicity of an activation function|multiplicity]] $\mu$ of the activation, this expansion gives the approximation that the source then uses: the derivative is approximately the monomial of degree $\mu-1$,

$$\varphi'\bigl(W^{(k)}_j x^{(k-1)}\bigr) \approx \frac{\varphi^{(\mu)}(0)}{(\mu-1)!}\bigl(W^{(k)}_j x^{(k-1)}\bigr)^{\mu-1} .$$

The quote below keeps the source's symbols: `p` for the multiplicity and `\gamma` for the order of the expansion, which this note writes as $\nu$.

```quote
#### Assumption 2 .

During the initial stage of condensation, Taylor expansion of each corresponding activated neurons holds, i.e.,

$$\sigma^{\prime}(\bm{W}^{[k]}_{j}\bm{x}^{[k-1]})=\sigma^{\prime}(0)+\dots+\frac{\sigma^{(\gamma)}(0)}{(\gamma-1)!}(\bm{W}^{[k]}_{j}\bm{x}^{[k-1]})^{\gamma-1}+O((\bm{W}^{[k]}_{j}\bm{x}^{[k-1]})^{\gamma})$$
```

> [!notation]
> - $\nu$ — the order to which the Taylor expansion of the derivative of the activation is taken in the statement of the assumption; the source writes it `\gamma`.

## Remarks

- The condition is on the **run**, not on the initialization alone: it says the expansion stays valid for the whole period considered, which the source calls the initial stage. It is the condition that lets the source count the roots of the direction field.
- The source writes the layer index as a superscript in square brackets, `\bm{W}^{[k]}`, and the activation as `\sigma`; this wiki writes the layer index as $W^{(k)}$ and the activation as $\varphi$ ([[Notation]]).
- It is what makes the small-initialization analysis work: with the weights near zero, the derivative of the activation is approximately a monomial of degree $\mu-1$ (the source's Eq. 7), and the direction field of the weights has a finite number of stable lines (Remark 1 of [[zhou2021condensation]]).
---
type: definition
kind: quantity
summary: The number of layers over which the correlation of two inputs approaches its fixed point, given by minus one over the logarithm of the slope of the correlation map.
source: "[[schoenholz2017deep]]"
locator: "Section 3, eqs. (8) and (9)"
uses: ["[[Correlation of two inputs after l layers]]"]
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

The **correlation depth scale** $\xi_c$ of a random network at initialization is the number of layers over which the distance of the [[Correlation of two inputs after l layers|correlation]] from its fixed point falls by a factor $\mathrm{e}$:

$$|c^{(l)} - c^\star| \sim \mathrm{e}^{-l/\xi_c} \quad \text{for large } l ,$$

where $c^\star$ is the fixed point of the correlation map. It is given by

$$\xi_c^{-1} = -\log\Bigl(\sigma_w^2 \, \mathbb{E}\bigl[\varphi'(u_1^\star)\, \varphi'(u_2^\star)\bigr]\Bigr),$$

with $u_1^\star = \sqrt{q^\star}\,\zeta_1$ and $u_2^\star = \sqrt{q^\star}\bigl(c^\star \zeta_1 + \sqrt{1-(c^\star)^2}\,\zeta_2\bigr)$. In the ordered phase, where $c^\star = 1$, it is $\xi_c^{-1} = -\log \chi_1$, with $\chi_1$ the slope of the correlation map at one.

```quote
Next, we consider eq. 4. Using a similar argument (detailed in Appendix 7.2) we can expand about $c^{l}_{ab}=c^{*}+\epsilon^{l}$ to find an asymptotic recurrence relation,

$$\epsilon^{l+1}=\epsilon^{l}\left[\sigma_{w}^{2}\int\mathcal{D}z_{1}\mathcal{D}z_{2}\phi^{\prime}(u_{1}^{*})\phi^{\prime}(u_{2}^{*})\right]+\mathcal{O}((\epsilon^{l})^{2}).$$

(8)

Here $u_{1}^{*}=\sqrt{q^{*}}z_{1}$ and $u_{2}^{*}=\sqrt{q^{*}}(c^{*}z_{1}+\sqrt{1-(c^{*})^{2}}z_{2})$. Thus, once again, we expect that for large $l$ this recurrence will have an exponential solution, $\epsilon^{l}\sim e^{-l/\xi_{c}}$, with $\xi_{c}$ given by

$$\xi_{c}^{-1}=-\log\left[\sigma_{w}^{2}\int\mathcal{D}z_{1}\mathcal{D}z_{2}\phi^{\prime}(u_{1}^{*})\phi^{\prime}(u_{2}^{*})\right].$$

(9)

In the ordered phase $c^{*}=1$ and so $\xi_{c}^{-1}=-\log\chi_{1}$. Since the transition between order and chaos occurs when $\chi_{1}=1$ it follows that $\xi_{c}$ diverges at any order-to-chaos transition so long as $q^{*}$ and $c^{*}$ exist.
```

> [!notation]
> - $\xi_c$ — the correlation depth scale: the number of layers over which the correlation approaches its fixed point.
> - $c^\star$ — the fixed point of the correlation map, a number that depends on the weight and bias variances.

## Remarks

- The scale is a number of layers and is positive when the correlation approaches its fixed point, which is the case in both phases: in the chaotic phase the fixed point is below one and the correlation approaches it from whichever side it starts on.
- [[schoenholz2017deep]] write the scale as `\xi_c` and the fixed point as `c^{*}`; the wiki writes $c^\star$. The paper writes the two Gaussian arguments of the integrand as `z_{1}` and `z_{2}`; the wiki writes $\zeta_1$ and $\zeta_2$, as [[Correlation of two inputs after l layers]] does.
- The same section defines a second, shorter scale for the squared length, $\xi_q$, which the wiki does not name: the length map is farther from the identity than the correlation map, so the squared length converges within a few layers.

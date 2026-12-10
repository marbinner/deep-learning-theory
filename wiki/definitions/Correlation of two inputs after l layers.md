---
type: definition
kind: quantity
summary: The correlation coefficient between the preactivations of two inputs in the same layer of a random network at initialization, and the map that gives it in the next layer.
source: "[[poole2016exponential]]"
locator: "Section 3, eqs. (4)-(7)"
uses: ["[[Squared length of a layer at initialization]]"]
review: draft
---

The **correlation** $c^{(l)}$ of two inputs $x$ and $x'$ after $l$ layers of a network at initialization is the average over the units of the layer of the product of the two preactivations, divided by the geometric mean of their squared lengths [[Squared length of a layer at initialization]]:

$$c^{(l)} = \frac{\frac{1}{m_l} \sum_{j=1}^{m_l} z^{(l)}_j(x)\, z^{(l)}_j(x')}{\sqrt{q^{(l)}(x)\, q^{(l)}(x')}} .$$

Once the squared lengths of both inputs have reached the fixed point $q^\star$ of the length map, the correlation obeys the *correlation map*

$$c^{(l)} = \frac{\sigma_w^2 \, \mathbb{E}\bigl[\varphi(u_1)\varphi(u_2)\bigr] + \sigma_b^2}{q^\star}, \qquad
u_1 = \sqrt{q^\star}\,\zeta_1, \quad u_2 = \sqrt{q^\star}\Bigl(c^{(l-1)}\zeta_1 + \sqrt{1-(c^{(l-1)})^2}\,\zeta_2\Bigr) ,$$

in which $\zeta_1$ and $\zeta_2$ are independent standard normal variables. Its slope at $c^{(l-1)} = 1$ is

$$\chi_1 = \sigma_w^2 \, \mathbb{E}_\zeta\Bigl[\varphi'\bigl(\sqrt{q^\star}\,\zeta\bigr)^2\Bigr] .$$

```quote
The dynamics of the two diagonal terms are each theoretically predicted by the length map in (3). We derive (see SM) a correlation map $\mathcal{C}$ that predicts the layer-wise dynamics of $q^{l}_{12}$:

$\displaystyle q^{l}_{12}=\mathcal{C}(c^{l-1}_{12},\,q^{l-1}_{11},\,q^{l-1}_{22}\,|\,\sigma_{w},\sigma_{b})\equiv\,\sigma_{w}^{2}\int\,\mathcal{D}z_{1}\,\mathcal{D}z_{2}\,\phi\left(u_{1}\right)\phi\left(u_{2}\right)+\sigma_{b}^{2},$

(5)

$\displaystyle u_{1}=\sqrt{q^{l-1}_{11}}z_{1},\qquad u_{2}=\sqrt{q^{l-1}_{22}}\left[c^{l-1}_{12}z_{1}+\sqrt{1-(c^{l-1}_{12})^{2}}z_{2}\right],$

where $c^{l}_{12}=q^{l}_{12}(q^{l}_{11}q^{l}_{22})^{-1/2}$ is the correlation coefficient.
Here $z_{1}$ and $z_{2}$ are independent standard Gaussian variables, while $u_{1}$ and $u_{2}$ are correlated Gaussian variables with covariance matrix $\langle u_{a}u_{b}\rangle=q^{l-1}_{ab}$.
```

> [!notation]
> - $c^{(l)}$ — the correlation coefficient of two inputs after $l$ layers.
> - $q^\star$ — the fixed point of the length map, a number that depends on the weight and bias variances.
> - $\zeta_1$, $\zeta_2$ — independent standard normal variables.
> - $u_1$, $u_2$ — the two correlated Gaussian preactivations of the preceding layer, as functions of the two standard normal variables.
> - $\chi_1$ — the slope of the correlation map at a correlation of one.

## Remarks

- [[poole2016exponential]] write the correlation of two inputs after $l$ layers as `c^l_{12}` and the slope at one as `\chi_1`; the wiki writes $c^{(l)}$ and $\chi_1$. The source's `\mathbf{h}^{l}` and `q^{l}_{ab}` are the preactivations and their inner products; $q^{(l)}$ is the diagonal case.
- The map is written for two inputs of the same squared length $q^\star$, which is the case the theory uses. Before the lengths converge, the map takes both squared lengths as arguments.
- The slope $\chi_1$ is the factor by which a small perturbation of the preactivations is stretched in one layer, averaged over the weights and over the Gaussian preactivations.

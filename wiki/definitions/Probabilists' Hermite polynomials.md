---
type: definition
kind: object
summary: The probabilists' Hermite polynomials are the monic orthogonal polynomials of the standard Gaussian, with He_k of degree k and expected product k! for equal indices and zero otherwise.
source: "[[odonnell2014analysis]]"
locator: "Definition 11.29 and Definition 11.32"
review: draft
---

The **probabilists' Hermite polynomials** $(\mathrm{He}_k)_{k \ge 0}$ are the polynomials of one real variable defined by the generating function

$$\exp\left(tz - \frac{t^2}{2}\right) = \sum_{k=0}^{\infty} \frac{\mathrm{He}_k(z)}{k!}\, t^k,$$

equivalently by the Rodrigues formula

$$\mathrm{He}_k(z) = (-1)^k \exp\left(\frac{z^2}{2}\right) \frac{\mathrm{d}^k}{\mathrm{d}z^k} \exp\left(-\frac{z^2}{2}\right).$$

The first four are $\mathrm{He}_0(z) = 1$, $\mathrm{He}_1(z) = z$, $\mathrm{He}_2(z) = z^2 - 1$ and $\mathrm{He}_3(z) = z^3 - 3z$, and $\mathrm{He}_k$ has degree $k$ and leading coefficient one. For $Z \sim \mathcal{N}(0, 1)$ they are orthogonal under the standard Gaussian measure,

$$\mathbb{E}\bigl[\mathrm{He}_j(Z)\,\mathrm{He}_k(Z)\bigr] = k!\,\delta_{jk},$$

so that the polynomials $\mathrm{He}_k/\sqrt{k!}$ are orthonormal. For a multi-index $\alpha$ and $z \in \mathbb{R}^d$, the **multivariate Hermite polynomial** is $\mathrm{He}_\alpha(z) = \prod_{j=1}^{d} \mathrm{He}_{\alpha_j}(z_j)$, of total degree $\lvert \alpha \rvert = \sum_j \alpha_j$, and

$$\mathbb{E}\bigl[\mathrm{He}_\alpha(Z)\,\mathrm{He}_\beta(Z)\bigr] = \alpha!\,\delta_{\alpha\beta}, \qquad \alpha! = \prod_{j=1}^{d} \alpha_j!,$$

for a standard Gaussian vector $Z \in \mathbb{R}^d$.

```quote
Definition 11.29. The probabilists' Hermite polynomials $(H_{j})_{j\in\mathbb{N}}$ are the univariate polynomials defined by the identity (11.8). An equivalent definition (Exercise 11.9) is $$H_{j}(z)=\frac{(-1)^{j}}{\varphi(z)}\cdot\frac{\mathrm{d}^{j}}{\mathrm{d}z^{j}}\varphi(z).$$ (11.10) The normalized Hermite polynomials $(h_{j})_{j\in\mathbb{N}}$ are defined by $h_{j}=\frac{1}{\sqrt{j!}}H_{j}$; the first four are given explicitly in (11.5). For brevity we'll simply refer to the $h_{j}$'s as the "Hermite polynomials", though this is not standard terminology.
```

> [!notation]
> - $z$ — the argument of a Hermite polynomial, a point of $\mathbb{R}$ or $\mathbb{R}^d$.
> - $Z$ — a standard normal random variable, or a standard Gaussian vector in $\mathbb{R}^d$.
> - $\mathrm{He}$ — the probabilists' Hermite polynomial: $\mathrm{He}_k$ is the polynomial of degree $k$ in one variable, and $\mathrm{He}_\alpha$ is the product over the coordinates of a multi-index $\alpha$.
> - $\alpha$ — a multi-index, a vector of non-negative integers.
> - $\beta$ — a second multi-index.
> - $\delta$ — the Kronecker delta, one if its subscripts are equal and zero otherwise.

## Remarks

- The source writes the monic polynomial as `H_j` and the normalized one as `h_j`; this note writes the monic polynomial $\mathrm{He}_k$, the standard symbol of the probabilists' Hermite polynomials, and writes the normalized one as $\mathrm{He}_k/\sqrt{k!}$ without a symbol of its own. Some notes of the wiki call the polynomial `He_k` and mean the normalized one, and some include the factorial in the coefficient; check which convention a note uses before comparing coefficients with it.
- The polynomials are the Gram--Schmidt orthogonalization of $1, z, z^2, \dots$ under the standard Gaussian measure, which is how the source introduces them; the generating function and the Rodrigues formula are the two explicit definitions (Definition 11.29).
- Other normalizations are common: the physicists' Hermite polynomials use the weight $\exp(-z^2)$, and they are these polynomials with the argument scaled by $\sqrt{2}$ and the result multiplied by $2^{k/2}$. A formula taken from a source in that convention has to be translated before it is compared with this one.
---
type: result
summary: "In a deep ReLU network with symmetric unit-variance initialization, the second moment of the on-diagonal tangent kernel relative to its squared mean grows exponentially in the depth-to-width ratio."
rigor: proved
kind: theorem
provenance: published
source: "[[hanin2019finite]]"
locator: "Theorem 1"
assumes: ["[[Symmetric unit-variance initialization with finite fourth moment]]"]
uses: ["[[Neural tangent kernel (definition)]]"]
independent-of: [data, target, objective, algorithm, regime]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Finite-width corrections]]"]
review: draft
---

Consider the fully connected ReLU network of [[Symmetric unit-variance initialization with finite fourth moment]] with depth $L$, hidden widths $m_1,\ldots,m_{L-1}$, input dimension $d$ and scalar linear output layer. Let $\hat\Theta_0(x,x)$ be the on-diagonal finite-width [[Neural tangent kernel (definition)|neural tangent kernel]] at initialization on a fixed input $x$, and put

$$\beta = \sum_{l=1}^{L} \frac{1}{m_l} .$$

Then

$$\mathbb{E}\left[\hat\Theta_0(x,x)\right] = L\left(\frac{1}{2}+\frac{\lVert x\rVert_2^2}{d}\right),$$

and $\mathbb{E}[\hat\Theta_0(x,x)^2]$ is bounded above and below by universal constants times an explicit sum of terms in the widths and $\lVert x\rVert_2^2$, multiplied by $\exp(5\beta)$ and by $1+O\bigl(\sum_{l=1}^{L} 1/m_l^2\bigr)$. In particular, when all hidden layer widths equal $m$ and the depth is $L$, with $\beta=L/m$,

$$\frac{\mathbb{E}\left[\hat\Theta_0(x,x)^2\right]}{\mathbb{E}\left[\hat\Theta_0(x,x)\right]^2} \simeq \exp(5\beta)\left(1+O(\beta/m)\right).$$

Consequently, in the deep and wide double-scaling limit $L,m\to\infty$ with $\beta=L/m$ bounded away from zero and infinity, the neural tangent kernel does not converge to a constant in probability. This contrasts with the wide and shallow regime in which depth is fixed and width tends to infinity.

```quote
We have
$${\mathbb{E}}\left[K_{\mathcal{N}}(x,x)\right]~=~d\left(\frac{1}{2}+\frac{\left\lVert x\right\rVert_{2}^{2}}{n_{0}}\right).$$
Moreover, we have that ${\mathbb{E}}\left[K_{\mathcal{N}}(x,x)^{2}\right]$ is bounded above and below by universal constants times
$\displaystyle\exp\left(5\beta\right)\left(\frac{d^{2}\left\lVert x\right\rVert_{2}^{4}}{n_{0}^{2}}~+~\frac{d\left\lVert x\right\rVert_{2}^{2}}{n_{0}}\sum_{j=1}^{d}e^{-5\sum_{i=1}^{j}\frac{1}{n_{i}}}~+~\sum_{\begin{subarray}{c}i,j=1\\ i\leq j\end{subarray}}^{d}e^{-5\sum_{i=1}^{j}\frac{1}{n_{i}}}\right),\qquad\beta~=~\sum_{i=1}^{d}\frac{1}{n_{i}}$
times a multiplicative error $\left(1+O\left(\sum_{i=1}^{d}\frac{1}{n_{i}^{2}}\right)\right)$, where $f\simeq g$ means $f$ is bounded above and below by universal constants times $g.$ In particular, if all the hidden layer widths are equal (i.e. $n_{i}=n$, for $i=1,\ldots,d-1$), we have
$$\frac{{\mathbb{E}}\left[K_{\mathcal{N}}(x,x)^{2}\right]}{{\mathbb{E}}\left[K_{\mathcal{N}}(x,x)\right]^{2}}~\simeq~\exp\left(5\beta\right)\left(1+O\left(\beta/n\right)\right),\qquad\beta=d/n.$$
This result shows that in the deep and wide double scaling limit
$$n_{i},d\rightarrow\infty,\qquad 0<\lim_{n_{i},d\rightarrow\infty}\sum_{i=1}^{d}\frac{1}{n_{i}}<\infty,$$
the NTK does not converge to a constant in probability. This is contrast to the wide and shallow regime $n_{i}\rightarrow\infty$ and $d<\infty.$ is fixed.
```

> [!notation]
> - $\beta$ — the sum of the reciprocal layer widths, called the inverse temperature in the source.

## Proof

In the source, Section 4 and Sections 5–7 express the moments of the kernel as sums over paths in the computation graph and estimate the resulting combinatorial sums.

## Remarks

- The source writes $\mathcal{N}$ for the network, $d$ for the depth, $n_j$ for layer widths, $n$ for the common hidden width and $n_0$ for the input dimension; this wiki writes $\hat\Theta_0$ for the finite-width tangent kernel at initialization, $L$ for depth, $m_j$ for widths, $m$ for the common width and $d$ for the input dimension.
- The theorem concerns the kernel at initialization; it does not by itself give the first training step at which the trained network departs from its linearization.

---
type: result
summary: "In a zero-bias fully connected ReLU network with Kaiming initialization and empirical mean squared error, the expected top initial Hessian eigenvalue is at most of order width times depth, with a matching bound on the inverse threshold."
rigor: proved
kind: corollary
provenance: published
source: "[[iyer2023maximal]]"
locator: "Theorem 1 and Corollary 2"
assumes: ["[[Kaiming normal initialization of a fully connected ReLU network]]", "[[Mean squared error]]", "[[One fixed input with squared norm equal to the input dimension]]", "[[Zero-mean unit-variance target]]"]
independent-of: ["algorithm", "regime"]
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

Let $f$ be a fully connected ReLU network of depth $L$ with zero biases and independent Gaussian weights of variance $2/m_{l-1}$ in layer $l$ ([[Kaiming normal initialization of a fully connected ReLU network]]), where $m_0=d$ and the widths satisfy $c m \le m_l \le C m$ for fixed constants $c,C>0$ and a width parameter $m$. For a fixed network input $x\in\mathbb{R}^d$ with $\lVert x\rVert^2=d$ (the source writes the input dimension $n_0=d$), let $\lambda_{\max}(H_0)$ be the largest eigenvalue of the Hessian of the empirical [[Mean squared error|mean squared error]] with respect to the weights at initialization; the source's proof in Appendix H writes the effective Hessian for a single input-output pair $(x,y)$ and uses that $y$ has mean zero and variance one. Then there is a constant $\kappa>0$, depending only on $d$, $c$ and $C$, such that

$$\mathbb{E}\bigl[\lvert\lambda_{\max}(H_0)\rvert\bigr] \le \kappa m L\bigl(1+O(m^{-1})\bigr), \qquad \mathbb{E}\left[\frac{2}{\lvert\lambda_{\max}(H_0)\rvert}\right] \ge \frac{1}{\kappa m L}\bigl(1+O(m^{-1})\bigr).$$

The expectations are over the random initialization. The same bounds hold for LeCun initialization with $\kappa$ replaced by $2^{-L/2}\kappa$.

> [!notation]
> - $\kappa$ — a positive constant depending only on the input dimension and the width-range constants.
> - $c$, $C$ — positive constants fixing the range of the hidden layer widths.

```quote
#### Corollary 2 (Precise Statement of Corollary 1 ) .
With the notation of Theorem 1, denote by $\lambda_{1}$ the largest eigenvalue of the Hessian of an empirical MSE loss. There exists a constant $K>0$ depending only on the constants $n_{0},C,c$ from Theorem 1 such that
$$\mathbb{E}\left[\left|\lambda_{1}\right|\right]\leq KnL\left(1+O(n^{-1})\right)\quad\text{and}$$
$$\mathbb{E}\left[2/\text{sharpness}\right]=\mathbb{E}\left[2/\left|\lambda_{1}\right|\right]\geq\frac{1}{KnL}\left(1+O(n^{-1})\right).$$
These results hold for Kaiming initialization. For LeCun initialization the same results hold, except $K$ must be replaced by $2^{-L/2}K$.
```

## Proof

The source proves Theorem 1 in Appendix H by a recursive computation of the expected squared Frobenius norm of the effective loss Hessian over the Gaussian weights, and obtains Corollary 2 from the inequality that the largest eigenvalue is at most the Frobenius norm and from convexity of the reciprocal. The source's width parameter is written $n$, its hidden layer widths $n_l$, the largest Hessian eigenvalue $\lambda_1$, and the sharpness the same $\lambda_1$; the input dimension is $n_0$.

## Remarks

- The result bounds the inverse of the initial sharpness, so it shows that the initial threshold $2/\lambda_{\max}(H_0)$ is at least of order $m L$, but it does not relate that threshold to the largest step size that still converges. It is stated for fully connected ReLU networks at initialization, not for residual networks.
- The source states the bound in expectation; it does not give a high-probability bound for every initialization, and $K$ may depend on the input dimension and the width-range constants.
- The source's Corollary 1 states the informal order $O(\text{depth}\times\text{width})$ for the expected sharpness and $\Omega(1/(\text{depth}\times\text{width}))$ for the expected inverse threshold; Corollary 2 gives the precise constants quoted above.

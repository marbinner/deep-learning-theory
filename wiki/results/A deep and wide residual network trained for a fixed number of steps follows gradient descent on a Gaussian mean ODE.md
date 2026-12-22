---
type: result
summary: The output of a residual network of two-layer blocks after a fixed number of gradient steps is close to that of a Gaussian mean ODE, with an explicit error in the depth, the width, the hidden dimension and the spectrum of the data.
rigor: proved
kind: theorem
provenance: published
source: "[[chaintron2026infinite]]"
locator: "Section 3.2, Theorem 1"
assumes: ["[[Two-layer residual blocks divided by the depth times the block width]]", "[[Random Gaussian embeddings and independent sub-Gaussian block weights]]", "[[A fixed number of gradient descent steps with rates scaled to the depth and the width]]", "[[Loss gradient Lipschitz in the prediction and bounded at zero]]", "[[Activation is finite at zero with bounded Lipschitz derivative]]", "[[Data distribution with bounded support]]", "[[Depth times block width large against the hidden dimension]]"]
independent-of: [target]
uses: ["[[Gaussian mean ODE]]"]
proof-uses: ["[[Averaging over depth brings a trained residual network close to its mean ODE at any block width]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Infinite-depth limits]]", "[[Interaction between depth and width limits]]"]
review: draft
---

Take a residual network with $L$ [[Two-layer residual blocks divided by the depth times the block width|two-layer blocks of width $m$, divided by the depth times the block width]], and a hidden state of dimension $D$. Its [[Random Gaussian embeddings and independent sub-Gaussian block weights|embeddings start Gaussian and its block weights start independent, centred and sub-Gaussian]]. The [[Data distribution with bounded support|data are bounded]], the [[Loss gradient Lipschitz in the prediction and bounded at zero|gradient of the loss is Lipschitz in the prediction]], and the activation is twice continuously differentiable with [[Activation is finite at zero with bounded Lipschitz derivative|bounded first and second derivatives]]. If the block weights do not start Gaussian, the activation has four continuous derivatives, each of them bounded.

Train the network for [[A fixed number of gradient descent steps with rates scaled to the depth and the width|$T$ steps of gradient descent]], and let $\hat f_t$ be the function it computes after $t$ steps. Let $f_t$ be the function of the [[Gaussian mean ODE]] with neurons of the same initial variances, after $t$ steps of gradient descent on the same risk with the same learning rate, started from the embeddings $W_{\mathrm{in}}x=(x,0)$ and $W_{\mathrm{out}}y=(0,Q^{1/2}y)$. Let $\mu_1\geq\mu_2\geq\dots$ be the eigenvalues of the input second moment $\mathbb{E}\,xx^\top$ and of $Q$, listed together. For $\delta\in(0,1/2)$ write $\Lambda=\log\bigl(C_T(T+1)L^2m/\delta\bigr)$.

There are a constant $A$ and a constant $C_T$ that depends on the number of steps $T$ such that, for every integer $r$ from $1$ to $D$, if

$$L\geq C_T,\qquad Lm\geq C_T(D+\Lambda),\qquad D\geq A\bigl(r+\log(A/\delta)\bigr),$$

then with probability at least $1-\delta$

$$\max_{t\leq T}\lVert\hat f_t-f_t\rVert_{L_2}\leq C_T\left[\frac1L+\Lambda^{(T+2)/2}\sqrt{\frac{D}{Lm}}+\Bigl(\sum_{j>r}\mu_j\Bigr)^{1/2}+\sqrt{\frac{r+\log(AD/\delta)}{D}}\,\right] .$$

The constants depend on the bounds in the conditions and on the learning rate. They do not depend on $L$, $m$, $D$, the input and output dimensions or the size of the training sample. The integer $r$ is a parameter of the proof, and the bound holds with the best choice of it.

For a fixed data distribution and a fixed number of steps the error therefore vanishes along every sequence of sizes with $L\to\infty$, $D\to\infty$ and $D/(Lm)\to0$ faster than a power of the logarithm $\Lambda$ grows, and the limit is the same for all of them.

> [!notation]
> - $\hat f_t$ — the function that the residual network computes after $t$ gradient steps.
> - $\mu_j$ — the eigenvalues, in decreasing order, of the covariance that the initial embeddings have: those of $\mathbb{E}\,xx^\top$ and of $Q$ together.
> - $r$ — the number of leading eigenvalues kept in the bound, a free parameter.
> - $A$ — a constant that depends only on the bounds in the conditions.
> - $C_T$ — a constant that depends on the bounds in the conditions, on the learning rate and on the number of steps $T$.

```quote
If $L\geq C_{B,K}$, $LM\geq C_{B,K}(D+t)$ and $D\geq C(r+\log(C/\delta))$, then with probability at least $1-\delta$,

$\displaystyle\max_{k\leq K}\|\widehat{f}_{k,D}-f_{k}\|_{L^{2}(\mu;\mathcal{Y})}$ $\displaystyle\leq C_{B,K}\bigg[\frac{1}{L}+t^{(K+2)/2}\sqrt{\frac{D}{LM}}+\left(\sum_{j>r}\lambda_{j}\right)^{1/2}+\sqrt{\frac{r+\log(CD/\delta)}{D}}\bigg].$ (37)

The constants are independent of $L,M,D$, the input and output dimensions, and the size of the dataset. One can minimize the bound over $r$, which is a proof parameter. [...] For a fixed $K$, the condition for the error to vanish is $L,D\to\infty$ and, up to a polylog factor, $D/(LM)\to 0$. There is no separate lower bound on $M$, so $M=1$ is allowed. This is a fixed-horizon statement, the constants may grow exponentially or faster with $K$.
```

## Proof

In the source, Section 3.3 and Appendices B to D, in up to three stages. First the network is compared with a mean ODE of the same dimension $D$ and the same initial embeddings ([[Averaging over depth brings a trained residual network close to its mean ODE at any block width]]). Then the mean ODE with random embeddings in dimension $D$ is compared with the one whose embeddings have the exact covariance, by a stability estimate for gradient descent. If the block weights are not Gaussian, a third stage replaces them by Gaussian ones, one coordinate at a time.

## Remarks

- **How long it holds.** The number of steps is fixed before the sizes grow. The source says that the constants may grow exponentially or faster with the number of steps, so the theorem says nothing about training until convergence.
- The four terms are the error of cutting the depth into $L$ steps, of sampling $Lm$ neurons, of the directions of the data that a hidden state of dimension $D$ cannot represent, and of the random embeddings. With embeddings along the principal components and Gaussian block weights, the last two become $\bigl(\sum_{j>D}\mu_j\bigr)^{1/2}$ (Section 3.2 of the source).
- The statement needs no lower bound on the block width: depth alone can supply the neurons that the average needs.
- In the source's test on CIFAR-10, with ten full-batch steps, $\tanh$ units and a much larger network in place of the limit, the error of the last hidden state falls as the power $-0.341$ of $D$, where the theory gives $-0.325$ for the measured spectrum. Over 219 shapes it falls as the power $-0.133$ of $LmD$, where the theory gives $-0.122$ for the best shapes (Section 3.4).
- [[A trained residual network at fixed width converges to its continuum training dynamics with mean-square error of order one over the depth]] is the counterpart at a fixed width: it holds in continuous training time over a fixed interval, for blocks of any form with bounded derivatives. Two-layer blocks whose weights are not bounded, as here, are outside its conditions.
- The source builds on two earlier papers by its authors, which it credits with the first of these limits under a lower bound on the block width and with the second for a training sample of fixed size (Sections 1.4 and 1.6).

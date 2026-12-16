---
type: result
summary: "After one SGD step on a single example from initialization, the expected relative change of the on-diagonal neural tangent kernel scales exponentially in the depth-to-width ratio."
rigor: proved
kind: theorem
provenance: published
source: "[[hanin2019finite]]"
locator: "Theorem 2"
assumes: ["[[Symmetric unit-variance initialization with finite fourth moment]]", "[[One SGD step on a single training example]]", "[[Squared loss]]"]
uses: ["[[Neural tangent kernel (definition)]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Finite-width corrections]]"]
review: draft
---

Consider the fully connected ReLU network of [[Symmetric unit-variance initialization with finite fourth moment]] with depth $L$, hidden widths $m_1,\ldots,m_{L-1}$, input dimension $d$ and scalar linear output layer. Take one step of [[Stochastic gradient descent (definition)|stochastic gradient descent]] on the [[Squared loss|squared loss]] according to [[One SGD step on a single training example]], with learning rate $\eta$, a batch of size one containing a fixed input $x$, and starting from the random initialization. Let $\hat\Theta_0(x,x)$ and $\hat\Theta_1(x,x)$ be the on-diagonal finite-width [[Neural tangent kernel (definition)|neural tangent kernel]] at initialization and after that step, and let $\beta=\sum_{l=1}^{L} 1/m_l$.

Then $\mathbb{E}[\eta^{-1}(\hat\Theta_1(x,x)-\hat\Theta_0(x,x))]$ is bounded above and below by universal constants times an explicit sum of terms in the widths and $\lVert x\rVert_2^2$, multiplied by $\exp(5\beta)$ and by $1+O\bigl(\sum_{l=1}^{L}1/m_l^2\bigr)$. In particular, when all hidden widths equal $m$, the depth is $L$, and $\beta=L/m$,

$$\frac{\mathbb{E}\left[\hat\Theta_1(x,x)-\hat\Theta_0(x,x)\right]}{\mathbb{E}\left[\hat\Theta_0(x,x)\right]} \simeq \frac{L\beta}{d}\exp(5\beta)\left(1+O(L/m^2)\right).$$

Thus, if the depth, width and input dimension grow so that $L^2/(m d)\to 0$, the expected one-step change of the kernel is negligible relative to its initial value; if $L/m$ is bounded away from zero and infinity and the input dimension is proportional to the depth, the average update has the same order of magnitude as the kernel itself.

```quote
We have that ${\mathbb{E}}\left[\lambda^{-1}\Delta K_{\mathcal{N}}(x,x)\right]$ is bounded above and below by universal constants times
$$\left[\frac{\left\lVert x\right\rVert_{2}^{4}}{n_{0}^{2}}\sum_{\begin{subarray}{c}i_{1},i_{2}=1\\ i_{i}<i_{2}\end{subarray}}^{d}\sum_{\ell=i_{1}}^{i_{2}-1}\frac{1}{n_{\ell}}e^{-5/n_{\ell}-6\sum_{i=i_{1}}^{\ell}\frac{1}{n_{i}}}~+~\frac{\left\lVert x\right\rVert_{2}^{2}}{n_{0}}\sum_{\begin{subarray}{c}i_{i},i_{2}=1\\ i_{1}<i_{2}\end{subarray}}^{d}e^{-5\sum_{i=1}^{i_{1}}\frac{1}{n_{i}}}\sum_{\ell=i_{1}}^{i_{2}-1}\frac{1}{n_{\ell}}e^{-6\sum_{i=i_{1}+1}^{\ell-1}\frac{1}{n_{i}}}\right]\exp\left(5\beta\right)$$
times a multiplicative error of size $\left(1+O\left(\sum_{i=1}^{d}\frac{1}{n_{i}^{2}}\right)\right)$, where as in Theorem 1, $\beta=\sum_{i=1}^{d}1/n_{i}.$ In particular, if all the hidden layer widths are equal (i.e. $n_{i}=n$, for $i=1,\ldots,d-1$), we find
$$\frac{{\mathbb{E}}\left[\Delta K_{\mathcal{N}}(x,x)\right]}{{\mathbb{E}}\left[K_{\mathcal{N}}(x,x)\right]}~\simeq~\frac{d\beta}{n_{0}}\exp\left(5\beta\right)\left(1+O\left(d/n^{2}\right)\right),\qquad\beta~=~d/n.$$
Observe that when $d$ is fixed and $n_{i}=n\rightarrow\infty,$ the pre-factor in front of $\exp\left(5d/n\right)$ scales like $1/n$. [...] In contrast, if $n_{i}\simeq n$ and $\beta=d/n$ is bounded away from $0,\,\infty$, and the $n_{0}$ is proportional to $d,$ the average update ${\mathbb{E}}\left[\Delta K_{\mathcal{N}}(x)\right]$ has the same order of magnitude as ${\mathbb{E}}\left[K_{\mathcal{N}}(x)\right]$.
```

> [!notation]
> - $\beta$ — the sum of the reciprocal layer widths, called the inverse temperature in the source.

## Proof

In the source, Sections 4–7 extend the sum-over-paths moment estimates of Theorem 1 to the first SGD update, using that the loss on the batch $\{x\}$ is the squared difference between the network output and its target label.

## Remarks

- The theorem measures the mean change of the kernel after one step, not the change in network predictions or the first step at which predictions differ substantially from the linearization.
- The source notes that larger batches and off-diagonal kernel entries are not covered by this computation.
- The source writes $\lambda$ for the learning rate; this wiki writes $\eta$.

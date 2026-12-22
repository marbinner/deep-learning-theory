---
type: result
summary: "A two-layer ReLU network with a fixed random second layer trained on XOR cluster data with flipped labels fits the training set, then reaches exponentially small test error while still fitting it."
rigor: proved
kind: theorem
provenance: published
source: "[[xu2024benign]]"
locator: "Theorem 3.1"
assumes: ["[[XOR cluster data with flipped labels]]", "[[Randomized label flipping]]", "[[Fixed random output layer]]", "[[Full-batch training]]", "[[Logistic loss]]"]
independent-of: []
shows: ["[[Grokking]]", "[[Benign overfitting]]"]
about: ["[[Cost of fitting corrupt labels]]"]
quantity: ["[[Classification error]]"]
models: ["[[Two-layer network]]"]
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

Let the data be [[XOR cluster data with flipped labels|XOR cluster data]]: two orthogonal means $\mu_1, \mu_2$ of equal norm $\mu$, each label carrying a mixture of two Gaussians of unit covariance at $\pm\mu_1$ or $\pm\mu_2$, with a constant fraction of the labels flipped, and the input dimension a large polynomial in the sample size under assumption (A2) of the source, which is what makes the training points near-orthogonal. Train a two-layer [[Multilayer perceptron|neural network]] of width $m$ with activation $\max(0, z)$, its second layer fixed at independent random signs $\pm 1/\sqrt m$, by [[Full-batch training|full-batch gradient descent]] on the [[Logistic loss|logistic loss]] from a Gaussian initialization, under assumptions (A1)–(A6) of the source: the square of the norm of the mean is at least $Cn^{0.51}\sqrt d$, the dimension at least $Cn^2\lVert\mu\rVert^2$, the flip rate at most $1/C$, the step size at most $1/(Cnd)$, the initialization satisfies $\omega_{\mathrm{init}}\,n\,m^{3/2}d \le \alpha\lVert\mu\rVert^2$, so that the step size is large relative to the initialization scale, and $m \ge Cn^{0.02}$. With probability at least $1 - n^{-\Omega(1)} - O(1/\sqrt m)$ over the data and the initialization:

- the classifier is correct on every training point for $1 \le t \le \sqrt n$ steps;
- at $t = 1$ its test error on the clean distribution is near-random, between $\tfrac{1}{2}(1 - n^{-\Omega(1)})$ and $\tfrac{1}{2}(1 + n^{-\Omega(1)})$;
- for $Cn^{0.01} \le t \le \sqrt n$ its test error is at most

$$\exp(-\Omega(n^{0.99}\lVert\mu\rVert^4/d)) = \exp(-\Omega(n^{2.01})).$$

The network therefore fits the whole training set, noise included, with near-random test error after one step and with exponentially small test error while still fitting it: the benign overfitting is reached by [[Grokking|grokking]].

```quote
#### Theorem 3.1 .

Suppose that Assumptions (A1)-(A6) hold. With probability at least $1-n^{-\Omega(1)}-O(1/\sqrt{m})$ over the random data generation and initialization of the weights, we have:

- •

The classifier $\operatorname{sgn}(f(x;W^{(t)}))$ can correctly classify all training datapoints for $1\leq t\leq\sqrt{n}$:

$$y_{i}=\operatorname{sgn}(f(x_{i};W^{(t)})),\quad\forall i\in[n].$$

- •

The classifier $\operatorname{sgn}(f(x;W^{(t)}))$ has near-random test error at $t=1$:

$$\tfrac{1}{2}(1-n^{-\Omega(1)})\leq{\mathbb{P}}_{(x,y)\sim P_{\text{clean}}}(y\neq\operatorname{sgn}(f(x;W^{(1)})))\leq\tfrac{1}{2}(1+n^{-\Omega(1)}).$$

- •

The classifier $\operatorname{sgn}(f(x;W^{(t)}))$ generalizes when $Cn^{0.01}\leq t\leq\sqrt{n}$:

$$\mathbb{P}_{(x,y)\sim P_{\text{clean}}}(y\neq\operatorname{sgn}(f(x;W^{(t)})))\leq\exp(-\Omega(n^{0.99}\|\mu\|^{4}/p))=\exp(-\Omega(n^{2.01})).$$
```

> [!notation]
> - $\mu$ — the norm $\lVert\mu_1\rVert = \lVert\mu_2\rVert$ of the cluster means, written without a subscript by the source; the source writes the means in bold as `\mu_{1},\mu_{2}`.
> - $C$ — a sufficiently large universal constant, on which the assumptions (A1)–(A6) and the time bounds of the theorem depend; the source writes it `C`.
> - $z$ — the argument of the activation; the source writes the pre-activation as $\langle w_j, x \rangle$ without a name for it.
> - $\alpha$ — the step size of the gradient descent; the source writes it `\alpha`.
> - $P_{\text{clean}}$ — the clean data distribution, without the flipped labels; the source writes it with the subscript `clean`.
> - $\omega_{\mathrm{init}}$ — the standard deviation of the Gaussian initialization of the weights; the source writes it `\omega_{\text{init }}` and says its square is the initialization variance.

## Proof

Theorem 3.1 of [[xu2024benign]], proved by a feature-learning analysis: one step of gradient descent gives a linear classifier that does not generalize, later steps learn features that do, and the proof tracks the ratio of the sigmoid losses of the samples, which stays close to one for $t \le \sqrt n$.

## Remarks

- On [[Cost of fitting corrupt labels]]: in one further setting the open problem's first reading is answered: on XOR cluster data with a constant fraction of the labels flipped, this two-layer ReLU network fits the whole training set, corruption included, for $1 \le t \le \sqrt n$ steps and has exponentially small test error on the clean distribution while it does so, so the ground-truth labels of the training points are the ones the fitted network predicts there — without early stopping, by grokking, and with no statement about the decision boundary between a clean and a corrupted example or about the distance to the initialization.
- The theorem needs an upper bound on the number of iterations: it gives no guarantee as $t \to \infty$, because the proof needs the ratio of the sigmoid losses of the samples to stay close to one, which the source shows only for $t \le \sqrt n$; the paper leaves longer training times to future work (Section 3).
- The source writes the input dimension as `p`; this wiki writes it $d$, the input dimension, and the statement above translates it.
- The source writes the means in bold and the norm with `\|`; this wiki writes them upright and $\lVert \cdot \rVert$.
- The source reads this as the first guarantee of benign overfitting in neural network classification for a non-linear data distribution, in contrast to the prior works that required a linearly separable distribution.
- The course of training resembles [[Grokking arises when a network first fits in the lazy regime and leaves it late]]: the first fit is close to that of a linear classifier, which cannot solve the task, and features are learned later, without explicit regularization (Section 5). It is not listed as support, because the source does not show that the network stays near its tangent kernel during the first fit.

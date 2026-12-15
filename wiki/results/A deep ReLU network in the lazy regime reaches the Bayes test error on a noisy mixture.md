---
type: result
summary: "A deep ReLU network trained in the lazy regime on a mixture with flipped labels has test error at most the flip rate plus a term that falls with the number of training samples over the Lipschitz constant of the trained network."
rigor: proved
kind: theorem
provenance: published
source: "[[zhu2023benign]]"
locator: "Theorem 1"
assumes: ["[[Deep ReLU network in the lazy regime with NTK initialization]]", "[[Bounded inputs of a deep ReLU network]]", "[[Neural tangent kernel separated between the classes]]", "[[Randomized label flipping]]", "[[Logistic loss]]"]
independent-of: []
shows: ["[[Benign overfitting]]"]
quantity: ["[[Classification error]]"]
models: ["[[Two-layer network]]"]
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

Let the data be the mixture model of [[zhu2023benign]] Section 3.1: a clean label drawn uniformly, a cluster component drawn from a product of strongly log-concave marginals plus the signed class direction, and labels flipped with a rate $\nu \in [0, 1/2)$, as [[Randomized label flipping]] states. Train a [[Deep ReLU network in the lazy regime with NTK initialization|deep ReLU network in the lazy regime]] on the [[Logistic loss|logistic loss]] under [[Bounded inputs of a deep ReLU network|Assumption 1]] and [[Neural tangent kernel separated between the classes|Assumption 2]] of the source, with a step size $\alpha \gtrsim L^{-2}(\log m)^{-5/2}$ and $\omega \le O(L^{-9/2}(\log m)^{-3})$, where $\omega$ is the radius of the ball around the initialization that the parameters stay in. The bound is on the network $f(x; W^{(n)})$ that the source's Algorithm 1 outputs at its stopping time $n$. With probability at least $1 - O(nL^2)\exp(-\Omega(m\omega^{2/3}L))$,

$$\mathbb{P}_{(x,y) \sim P}(y \ne \mathrm{sgn}(f(x; W^{(n)}))) \le \nu + \exp\left(-s\,\mathcal{K}\left(\frac{n\alpha(1-2\nu)C_{\mathrm{N}}}{\mathrm{Lip}_f}\right)^2\right),$$

where $s$ is the strength of the log-concavity of the cluster distribution, $\mathcal{K}$ the source's order of growth, and $\mathrm{Lip}_f$ the Lipschitz constant of the trained network.

The network fits the noisy training labels and its test error tends to the flip rate $\nu$: the overfitting is [[Benign overfitting|benign]], and the rate of the second term is set by the Lipschitz constant of the trained network, so that interpolating a smoother function gives a faster convergence rate.

```quote
#### Theorem 1 .

Given a DNN defined by Eq. 1 and trained by Algorithm 1 with a step size
$\alpha\gtrsim L^{-2}(\log m)^{-5/2}$. Then under Assumption 1 and 2, for $\omega\leq\mathcal{O}(L^{-9/2}(\log m)^{-3})$ and $\lambda>0$, with probability at least $1-\mathcal{O}(nL^{2})\exp(-\Omega(m\omega^{2/3}L))$, we have:

$$\begin{split}&\mathbb{P}_{(\bm{x},y)\sim P}(y\neq\mathrm{sgn}(f(\bm{x};\bm{W}^{(n)})))\\
\leq&\eta+\exp\bigg(-\lambda\Theta\bigg(\frac{n\alpha(1-2\eta)C_{N}}{\text{Lip}_{f(\bm{x};\bm{W}^{(n)})}}\bigg)^{2}\bigg)\,,\end{split}$$

where the $\eta$ is the noise rate defined in Section 3.1 and $C_{N}$ is defined in Assumption 2.
```

> [!notation]
> - $\nu$ — the label-flip rate, the noise rate of Section 3.1 of the source; the source writes it `\eta`, which the wiki reserves for the learning rate, so this note writes the flip rate $\nu$.
> - $s$ — the strength of the log-concavity of the cluster distribution; the source writes it `\lambda`, which the wiki reserves for the strength of a penalty, so this note writes it $s$.
> - $\mathcal{K}$ — the order of growth that the source writes as $\Theta$: $\mathcal{K}(n)$ stands for a quantity between two positive constants times $n$; the wiki's $\Theta$ is the neural tangent kernel, so the note writes the order of growth this way.
> - $\mathrm{Lip}_f$ — the Lipschitz constant of the trained network $f$; the source writes it `\text{Lip}` with the subscript `f`.
> - $C_{\mathrm{N}}$ — the kernel separation of [[Neural tangent kernel separated between the classes]]; the source writes it `C_{N}`.
> - $\omega$ — the radius of the ball around the initialization that the parameters stay in; the source writes it in bold as `\bm{\omega}` in one place and as `\omega` elsewhere.
> - $\alpha$ — the step size of the gradient descent.
> - $P$ — the joint distribution of the inputs and the labels; the source writes it upright as `P`.
> - $\mathrm{sgn}$ — the sign of a real number, $+1$ or $-1$; the source writes it upright as `\mathrm{sgn}`.

## Proof

Theorem 1 of [[zhu2023benign]], proved by a lower bound on the normalized margin of a deep ReLU network under the lazy regime, which transforms the Bayes-optimal test error to the expected risk and the Lipschitz constant of the network (Section 3.4 of the source).

## Remarks

- The bound is on the test error of the network $f(x; W^{(n)})$ that the source's Algorithm 1 outputs at the stopping time $n$, not on every interpolator, and the paper's framing is the extension of a two-layer result to depth, not a characterization of when features are learned.
- The source reads the bound as benign overfitting: the first term is the proportion of the wrong labels in the training data, and the second decreases with the square of the number of training samples over the Lipschitz constant, so interpolating smoother functions gives a faster convergence rate (Section 3.3 of the source).
- The source verifies [[Neural tangent kernel separated between the classes]] empirically on MNIST rather than proving it in general (Section 3.2).
- The source writes the flip rate as `η`, the log-concavity strength as `λ` and the order of growth as `\Theta`; this wiki reserves those symbols for the learning rate, the strength of a penalty and the neural tangent kernel, so this note writes them $\nu$, $s$ and $\mathcal{K}$.
---
type: assumption
summary: "The real-valued function over which the Wasserstein GAN takes its supremum is restricted to one-Lipschitz functions on the data space."
axis: architecture
source: "[[arjovsky2017wasserstein]]"
locator: "Section 3, Eq. (2) and Theorem 3"
review: draft
---

In the Wasserstein GAN the discriminator is a real-valued function $c$ on the data space, called the critic, and the class over which its expectation difference is maximized consists of the one-Lipschitz functions: $\lvert c(x) - c(x') \rvert \le \lVert x - x' \rVert$ for all $x, x' \in \mathcal{X}$, so its [[Lipschitz constant]] is at most one.

```quote
$$W(\mathbb{P}_{r},\mathbb{P}_{\theta})=\sup_{\|f\|_{L}\leq 1}\mathbb{E}_{x\sim\mathbb{P}_{r}}[f(x)]-\mathbb{E}_{x\sim\mathbb{P}_{\theta}}[f(x)]$$

(2)

where the supremum is over all the 1-Lipschitz functions
$f:\mathcal{X}\rightarrow\mathbb{R}$.
```

> [!notation]
> - $c$ — the critic: the real-valued function on the data space whose expectation difference is maximized; the source writes it `f`.

## Remarks

- This is the dual formula for the 1-Wasserstein distance in Section 3 of [[arjovsky2017wasserstein]], Eq. (2), and the constraint in its Theorem 3, which maximizes the same expectation difference over functions with Lipschitz constant at most one.
- The paper calls the optimizing function a critic rather than a discriminator; it is the function whose gradient is passed to the generator in the Wasserstein GAN.
- A function that is $K$-Lipschitz for a constant $K$ gives $K$ times the Wasserstein distance instead of the distance itself, as the source notes immediately after Eq. (2); the bound one fixes the scale.

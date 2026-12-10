---
type: result
summary: For data supported in a ball, the sampler stopped early and projected reaches the data in the 2-Wasserstein distance, with polynomially many steps.
rigor: proved
kind: corollary
provenance: published
source: "[[chen2023sampling]]"
locator: "Corollary 5"
assumes: ["[[Denoising diffusion sampler (definition)]]", "[[L2-accurate score estimate]]", "[[Bounded support of the data distribution]]"]
independent-of: [target, objective, regime]
architectures: ["[[Diffusion models]]"]
about: ["[[Sampling guarantees for diffusion models]]"]
review: draft
---

Assume that the data distribution $q$ has [[Bounded support of the data distribution|support in a ball of radius $r \ge 1$]] about the origin, and that the score estimate of [[Denoising diffusion sampler (definition)|the sampler]] is [[L2-accurate score estimate|accurate in L2 to $\varepsilon_{\mathrm{score}}$]]. Let $\tau \asymp \varepsilon^2/(\sqrt{d}\,(r \vee \sqrt{d}))$, and stop the sampler at time $T - \tau$, whose state targets the data noised for time $\tau$. Project that state onto the ball of radius $r_0 = \tilde\Theta(r)$ about the origin, and let $\hat q_{T-\tau}$ be the law of the projected state. Then

$$W_2(\hat q_{T-\tau}, q) \le \varepsilon ,$$

provided that the step size is chosen as in [[The total variation distance of the diffusion sampler is bounded by its score error]] and that $N = \tilde\Theta\bigl(d^3 r^8 (r \vee \sqrt{d})^4/\varepsilon^{12}\bigr)$, with $\varepsilon_{\mathrm{score}} \le \tilde O(\varepsilon)$.

```quote
Suppose that $q$ is supported on the ball of radius $R\geq 1$. Let $t\asymp\varepsilon^{2}/(\sqrt{d}\,(R\vee\sqrt{d}))$, and let $p_{T-t,R_{0}}$ denote the output of DDPM at time $T-t$ projected onto $\mathsf{B}(0,R_{0})$ for $R_{0}=\widetilde{\Theta}(R)$.
Then, it holds that $W_{2}(p_{T-t,R_{0}},q)\leq\varepsilon$, provided that the step size $h$ is chosen appropriately according to Theorem 2, $N=\widetilde{\Theta}(d^{3}R^{8}\,(R\vee\sqrt{d})^{4}/\varepsilon^{12})$, and $\varepsilon_{\rm score}\leq\widetilde{O}(\varepsilon)$.
```

> [!notation]
> - $W_2$ — the 2-Wasserstein distance between two probability distributions on $\mathbb{R}^d$: the square root of the least expected squared distance between the two points of a coupling of them.
> - $r_0$ — the radius of the ball onto which the sampler's state at time $T - \tau$ is projected.

## Proof

In the source, Section 5.5. The bound of [[The total variation distance of the diffusion sampler is bounded by its score error]] is applied to the data noised for time $\tau$, which the source shows in its Lemma 20 to have a Lipschitz score, a finite KL divergence from the Gaussian and a distance in $W_2$ from the data of at most the accuracy. The projection makes both distributions supported in the same ball, on which the Wasserstein distance is bounded by the total variation distance.

## Remarks

- The source writes the radius as `R`, the radius of the projection as `R_0`, the stopping time as `t`, and the metric as `\mathbf{W}_2`; this note writes them as $r$, $r_0$, $\tau$ and $W_2$, because $R$ is the risk and $t$ is training time in the wiki's notation.
- The source has two companions to this result: a bound in total variation for the noised data distribution, which is within a given Wasserstein distance of the data (Corollary 3), and a bound in the bounded-Lipschitz metric (Corollary 4). The number of steps of Corollary 4 has the tenth power of the accuracy, and this one the twelfth, because the projection to a ball adds a factor.
- The source says that a total variation guarantee is not possible here when the support is lower-dimensional, since the sampler's output has full support, and that the Wasserstein distance is the weaker statement that survives (Section 3.2).
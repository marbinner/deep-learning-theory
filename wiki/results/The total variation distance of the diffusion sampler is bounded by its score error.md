---
type: result
summary: The sampler's output is within a total variation distance of the data bounded by its score error, its step size and the distance of the data from the Gaussian.
rigor: proved
kind: theorem
provenance: published
source: "[[chen2023sampling]]"
locator: "Theorem 2"
assumes: ["[[Denoising diffusion sampler (definition)]]", "[[L2-accurate score estimate]]", "[[Lipschitz score of the noised data distribution]]", "[[Finite second moment of the data distribution]]", "[[Finite KL divergence of the data distribution from the Gaussian]]"]
independent-of: [target, objective, regime]
architectures: ["[[Diffusion models]]"]
about: ["[[Sampling guarantees for diffusion models]]"]
review: draft
---

Run the [[Denoising diffusion sampler (definition)|denoising diffusion sampler]] for time $T$ with step size $h = T/N$, with a score estimate that is [[L2-accurate score estimate|accurate in $L^2$ to $\varepsilon_{\mathrm{score}}$]], on a data distribution $q$ whose noised score is [[Lipschitz score of the noised data distribution|$\Lambda$-Lipschitz with $\Lambda \ge 1$]], which has a [[Finite second moment of the data distribution|finite second moment $M_2$]] and a [[Finite KL divergence of the data distribution from the Gaussian|finite KL divergence from the standard Gaussian]]. Suppose that $h \lesssim 1/\Lambda$. Then

$$\operatorname{TV}(\hat q_T, q) \lesssim \sqrt{\operatorname{KL}(q \,\Vert\, \mathcal{N}(0, I_d))}\,\mathrm{e}^{-T} + \bigl(\varepsilon_{\mathrm{score}} + \Lambda\sqrt{dh} + \Lambda\sqrt{M_2}\,h\bigr)\sqrt{T} .$$

In particular, suppose that the divergence $\operatorname{KL}(q \,\Vert\, \mathcal{N}(0, I_d))$ is at most polynomial in the dimension and that $\sqrt{M_2} \le d$. With $T \asymp \log\bigl(\operatorname{KL}(q \,\Vert\, \mathcal{N}(0, I_d))/\varepsilon\bigr)$ and $h \asymp \varepsilon^2/(\Lambda^2 d)$, the distance is $\tilde O(\varepsilon + \varepsilon_{\mathrm{score}})$ after $N = \tilde\Theta(\Lambda^2 d/\varepsilon^2)$ steps, so that $\operatorname{TV}(\hat q_T, q) \le \varepsilon$ follows from $\varepsilon_{\mathrm{score}} \le \tilde O(\varepsilon)$.

```quote
Suppose that Assumptions 1, 2, and 3 hold.
Let $p_{T}$ be the output of the DDPM algorithm (Section 2.1) at time $T$, and suppose that the step size $h\coloneqq T/N$ satisfies $h\lesssim 1/L$, where $L\geq 1$.
Then, it holds that

$\displaystyle\TV(p_{T},q)$
$\displaystyle\lesssim{\underbrace{\sqrt{\KL(q\mathbin{\|}\gamma^{d})}\exp(-T)}_{\text{convergence of forward process}}}+\,\,\,\,{\underbrace{(L\sqrt{dh}+L\mathfrak{m}_{2}h)\,\sqrt{T}}_{\text{discretization error}}}\,\,\,\,\,+{\underbrace{\varepsilon_{\rm score}\sqrt{T}}_{\text{score estimation error}}}\,.$
```

> [!notation]
> - $\operatorname{TV}$ — the total variation distance between two distributions on $\mathbb{R}^d$, a number in $[0, 1]$.
> - $\varepsilon$ — the target accuracy on the total variation distance.

## Proof

In the source, Section 5. The proof splits the distance into three terms by the triangle inequality and the data-processing inequality: the distance between the data noised for the final time and the standard Gaussian, which decays as the square root of the KL divergence; the distance between the algorithm started at the noised data and the exact reverse process, which Theorem 9 of the source bounds by Girsanov's theorem and an approximation argument, with Pinsker's inequality at the end; and the distance between the exact reverse process at its final time and the data, which is zero. Section 4 of the source explains why the argument is made on path measures rather than by an interpolation of the marginal distributions.

## Remarks

- The source writes the sampler's law at its final time as `p_T` and the data distribution as `q`; this note writes the sampler's law as $\hat q_T$, on the clock of [[Denoising diffusion sampler (definition)]].
- The source writes the second moment as `\mathfrak{m}_2^2`, so its term `L\mathfrak{m}_2h` is $\Lambda\sqrt{M_2}\,h$ here.
- The three terms are the source's own reading of the bound: the initialization at the Gaussian, the discretization of the reverse process, and the error of the score estimate.
- The iteration count is compared by the source with that of Langevin Monte Carlo under a log-Sobolev inequality, which it calls evidence that the dependence on the dimension and on the accuracy is of the right order. It is not a lower bound for the sampler.
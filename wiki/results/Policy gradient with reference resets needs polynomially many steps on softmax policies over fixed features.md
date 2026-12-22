---
type: result
summary: "For softmax policies over fixed features with a linear reward, PPO-NoClip reaches any accuracy in a number of gradient steps and samples that is polynomial in the inverse accuracy and linear in the base model's response coverage."
rigor: proved
kind: corollary
provenance: published
source: "[[huang2026theory]]"
locator: "Corollary 3.1; with constants, Corollary G.1"
assumes: ["[[PPO-NoClip]]", "[[Softmax policy over fixed features with a reward linear in them]]"]
proof-uses: ["[[Resetting the reference keeps a best response at least half as likely as in the base model on most prompts]]"]
independent-of: [data, initialization, regime]
excludes: ["[[Coverage collapse]]"]
about: ["[[Diversity under reward optimization]]", "[[Convergence of policy gradient methods]]"]
review: draft
---

Let the policy be a [[softmax policy over fixed features with a reward linear in them]], with $p$ parameters, size $M$ and no negative rewards, and train it from a base model in this class, with finite response coverage, by [[PPO-NoClip]] with penalty weight $\beta = M$. For any accuracy $\varepsilon > 0$ up to the largest reward and any $\delta \in (0,1)$, the learning rate, the batch size and the number of inner steps can be chosen such that after

$$T = \left\lceil \frac{M \log(2\,C(\mathbb{P}_{\mathrm{base}}))}{\varepsilon} \right\rceil$$

rounds the policy satisfies $J^\star - J(\mathbb{P}_T) \le \varepsilon$ with probability at least $1-\delta$, where $J^\star$ is the highest expected reward of any policy. In total the run uses

$$\tilde O\left(\frac{C(\mathbb{P}_{\mathrm{base}})\, M^3}{\varepsilon^3}\right) \text{ gradient steps} \qquad \text{and} \qquad \tilde O\left(\frac{C(\mathbb{P}_{\mathrm{base}})\, M^3\, (p + \log(1/\delta))}{\varepsilon^3}\right) \text{ sampled responses},$$

where $C(\mathbb{P}_{\mathrm{base}})$ is the [[response coverage of a policy|response coverage]] of the base model. In the same event, on all but a fraction $(2+\sqrt{2})/(8\sqrt{1+\log T})$ of the prompts, no $\mathbb{P}_t$ with $0 \le t \le T$ gives a best response less than half as often as the base model, so there is no [[coverage collapse]] on them.

```quote
Suppose that Section 2.2 holds, and let $B\vcentcolon=B_{\phi}B_{\star}$. In Algorithm 1, set $\eta=1/B$. Then, for any $\varepsilon\in(0,R_{\max}]$ and $\delta\in(0,1)$, there exist choices of $\alpha$, $N$, and $K$ (see Section G.3), with $T$ specified by Eq. 18, such that PPO-NoClip returns a policy $\pi_{\mathsf{post}}$ satisfying $J^{\star}-J(\pi_{\mathsf{post}})\leq\varepsilon$ with probability at least $1-\delta$
```

> [!notation]
> - $\varepsilon$ — the accuracy: how far below the highest expected reward the final policy may be.
> - $\delta$ — the probability that the guarantee fails.
> - $J^\star$ — the highest expected reward that any policy can have.

## Proof

The source proves it in Appendix G. With a penalty as strong as $\beta = M$, an inner iterate gives no response more than a constant times its probability under the reference, or less than a constant fraction of its probability under the target of the round. The penalized objective, which is not concave, then satisfies a local form of concavity with constant factors, and enough steps of gradient ascent on a large enough batch come within the tolerance of the round. [[Resetting the reference keeps a best response at least half as likely as in the base model on most prompts]] turns this into the statement on the reward and on the best responses.

## Remarks

- **Against the lower bound.** The example of [[Exact policy gradient can make the best response exponentially rare while the reward rises]] belongs to this class of policies, with $C(\mathbb{P}_{\mathrm{base}}) = 6$ and $M$ of order one. There, exact policy gradient on the fixed objective, at a learning rate of at most $1/5$, needs at least order $\exp(1/(4\sqrt{\varepsilon}))$ steps, and PPO-NoClip needs $\tilde O(\varepsilon^{-3})$ with sampled responses.
- **The source's name for this.** It calls an algorithm *coverage-preserving* if it reaches every accuracy, with high probability, in a number of gradient steps and samples that is polynomial in $C(\mathbb{P}_{\mathrm{base}})$, in the complexity of the class of policies, in $1/\varepsilon$ and in $\log(1/\delta)$ (Section 2.2).
- **The numbers are not a recipe.** The proof takes $225\,\mathrm{e}^{9}$, about $1.8$ million, times one over the tolerance of the round as the number of inner steps. In practice one to four gradient steps for a batch are common, as the source notes (Section 5).
- **The inner steps matter.** With one gradient step in each round the penalty has no effect, and the algorithm is plain policy gradient (see [[PPO-NoClip]]). The guarantee rests on solving each round, not on the reset alone.
- **A numerical example.** The source runs both methods with exact gradients on another problem with one prompt and 102 responses, where the best response earns $1$ and starts at probability $1/16$, a second one earns $0.8$ and starts at $1/3$, and the rest earn nothing. With a fixed reference the reward first reaches $0.99$ at step 7,364. With a reset every 100 steps it does so at step 2,911, and with a reset every 10 steps at step 520 (Appendix C.1).
- **Relatives.** The source proves guarantees of the same kind for a mean-baseline squared-loss algorithm modelled on that of Kimi K2 (Corollary 4.1) and for one that compares pairs of responses (Corollary 4.2). For a version with clipping and a finite class of policies it bounds the samples and assumes that each inner problem is solved (Corollary H.1).
- The source writes $M$ as `B`, $\beta$ as `1/η`, the learning rate as `α`, the batch size as `N` and $p$ as `d`.

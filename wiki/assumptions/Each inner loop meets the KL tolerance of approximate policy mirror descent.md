---
type: assumption
summary: "In every round, the policy that the inner loop returns is close in KL divergence to the target of the round, within a tolerance that shrinks with the square of the number of rounds."
axis: trajectory
source: "[[huang2026theory]]"
locator: "Theorem 3.1"
review: draft
---

In a run of [[approximate policy mirror descent]] with $T$ rounds from the base model $\mathbb{P}_{\mathrm{base}}$, every inner loop returns a policy that gives each response a positive probability and is close to the target of its round:

$$\operatorname{KL}(\mathbb{P}_{t+1} \,\Vert\, \mathbb{P}^\star_t) \le \frac{1}{64\, C(\mathbb{P}_{\mathrm{base}})\, T^2\, (1 + \log T)} \qquad \text{for every } 0 \le t < T,$$

where the divergence is averaged over prompts and $C(\mathbb{P}_{\mathrm{base}})$ is the [[response coverage of a policy|response coverage]] of the base model.

```quote
Given any $\eta>0$ and any sequence of policies $\left\{\pi_{t}\right\}_{t=0}^{T}$ with $\pi_{0}=\pi_{\mathsf{base}}$ and $\pi_{t}>0$, suppose that [...] It applies to any policy sequence $\left\{\pi_{t}\right\}_{t=0}^{T}$ satisfying the inner KL tolerance $\varepsilon_{\mathsf{in}}$ in Eq. 15.
```

## Remarks

- This is a condition on what the inner loops achieve. Whether a given algorithm achieves it has to be proved separately; for one it is, in [[Policy gradient with reference resets needs polynomially many steps on softmax policies over fixed features]].
- The tolerance is strict. With $C(\mathbb{P}_{\mathrm{base}}) = 6$ and $T = 100$ rounds it is about $5 \times 10^{-8}$.
- The source writes $1 + \log T$ as $\log(\mathrm{e}T)$.

---
type: result
summary: Under the river valley analysis, a decaying schedule that begins after the stable phase lowers the hill term of the expected loss linearly with the decaying rate while the iterates keep progressing along the river.
rigor: proved
kind: theorem
provenance: published
source: "[[wen2024river]]"
locator: "Theorem 3.5"
about: ["[[Choosing when to anneal]]"]
assumes: ["[[The loss is a river valley landscape]]"]
independent-of: [data, target, architecture, initialization, regime]
quantity: ["[[Suboptimality of an iterate]]"]
models: []
architectures: []
review: draft
---

Under the setting of the hill-term theorem at a constant rate — a [[The loss is a river valley landscape|river valley landscape]] with a straight river, the regularity assumptions of the source, and the Gaussian gradient noise of the source's Equation 4, zero along the river — and [[Stochastic gradient descent (definition)|SGD]], under the decaying schedule of the source's Equation 5, which starts at the step `k_s` and decays the rate over the stretch of `k_s` steps that follows it, up to $1.1$ times `k_s`, for every step $k$ in the decay phase there is a time near the accumulated intrinsic time at which the expected loss of the iterate minus the loss along the reference flow on the river is at most

$$(p-1)\,\eta_k\,\sigma^2/2 + \varepsilon_L ,$$

so the hill term scales linearly with the decaying rate $\eta_k$, and the iterates keep making progress along the river equal to the sum of the rates over the decay. When the oscillation is large compared with the loss changes along the river, the loss therefore appears to fall faster in the decay phase than in the stable phase. The source writes `d` for the number of parameters, as in the hill-term theorem, where this note writes that count $p$; $\sigma$ is the scale of the Gaussian noise in the hill directions, and $\eta_k$ the learning rate at step $k$ of the decay phase. The schedule of the source is the code `eta_k = eta / (2 + (k - k_s) eta gamma)`, where `k_s` is the step $\lceil T/\eta \rceil$: the stable-phase time divided by the learning rate.

```quote
Under the setting of Theorem 3.4, the SGD iterates (defined in Equation 4) with the learning rate schedule defined in Equation 5 satisfies that for any integer $k\in[k_{s},1.1k_{s}]$, there exists a $\tilde{t}\in[(1-\epsilon_{t})T(k),(1+\epsilon_{t})T(k)]$ satisfying that, [...] Compared with Theorem A.30, the hill component is now dominated by $(d-1)\eta_{k}\sigma^{2}/2$, scaling linearly with the decaying learning rate. When the oscillation level $\sigma$ is large compared to the loss changes along the river, the loss decrease can then appear faster in the decay phase than in stable phases.
```

> [!notation]
> - $T(k)$ — the accumulated intrinsic time by step $k$: the stable-phase time $T$ plus the sum of the rates over the decay.
> - $\varepsilon$ — the small errors of the approximation, $\varepsilon_t$ and $\varepsilon_L$, as in the hill-term theorem. The source writes them `epsilon`.

## Proof

The source proves it in Section A.7: the decay schedule maximises the loss decrease rate on a quadratic approximation of the loss near the river, and under it the expected loss keeps the same river-plus-hill decomposition as at a constant rate, with the hill term evaluated at the current, decaying, rate.

## Remarks

- The theorem says what the decay does to the two components of the loss: it removes the oscillation cost linearly in the rate, and it does not stop the progress along the river. It does not say when to start the decay or how long it should be; the source chooses the schedule to maximise the decrease rate on a quadratic, and the length of the decay phase in practice is a tuning question, as [[Choosing when to anneal]] asks.
- It is the formal counterpart of the two properties the source argues for in Section 2: a sustained high rate while progress along the river is what matters, and a final decay that reveals the progress.
- The bound is conditional on the river valley landscape, as in the hill-term theorem; it names no model system or architecture.
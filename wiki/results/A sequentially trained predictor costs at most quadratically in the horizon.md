---
type: result
summary: A policy fitted to an expert with zero-one loss ε under the expert's states costs at most the expert's cost plus T²ε over a horizon of T steps.
rigor: proved
kind: theorem
provenance: published
source: "[[ross2011reduction]]"
locator: "Theorem 2.1, Section 2.1"
assumes: ["[[Supervised imitation of an expert]]", "[[Zero-one loss against the expert]]"]
independent-of: [architecture, initialization, regime]
shows: ["[[Compounding of errors]]"]
quantity: ["[[Cost of a sequential policy]]"]
review: draft
---

Let a sequential decision problem have a horizon of $T$ steps, an immediate cost $c$ with values in the unit interval, and an expert policy $g^\star$. Let $\hat g$ be the policy returned by [[supervised imitation of an expert]], and let its [[zero-one loss against the expert|zero-one loss]] under the expert's distribution of states be $\varepsilon$:

$$\mathbb{E}_{s \sim \nu_{g^\star}}\bigl[ \varrho(s, \hat g) \bigr] = \varepsilon .$$

Then the [[cost of a sequential policy|cost]] of $\hat g$ over the horizon is at most that of the expert plus $T^2\varepsilon$:

$$J(\hat g) \le J(g^\star) + T^2 \varepsilon .$$

The bound holds for every policy class and every horizon, and it does not use a model system or an architecture: it is a statement about a sequential decision problem and the distribution of states that the fitted policy induces.

```quote
Assuming $\ell(s,\pi)$ is the 0-1 loss (or upper bound on the 0-1 loss) implies the following performance guarantee with respect to any task cost function $C$ bounded in $[0,1]$: Theorem 2.1 . (Ross and Bagnell, 2010) Let $\mathbb{E}_{s\sim d_{\pi^{*}}}[\ell(s,\pi)]=\epsilon$, then $J(\pi)\leq J(\pi^{*})+T^{2}\epsilon$.
```

> [!notation]
> - $\varepsilon$ — the per-step error rate of the predictor, measured on the inputs that the target induces.

## Proof

The source proves it in one line: it follows from the result of Ross and Bagnell (2010), because $\varepsilon$ upper bounds the 0-1 loss of the policy under the expert's distribution of states. The source does not reproduce the argument, and this note does not either.

## Remarks

- The bound is tight. The source says that there are problems on which a policy with that loss on the expert's states incurs an extra cost that grows quadratically in the horizon, and quotes Kääriäinen's sequence-prediction example, in which an error rate on the next output, with the previous correct output as input, gives an expected number of mistakes of order $T^2\varepsilon$ (Section 2.1).
- Structured prediction is the case of the theorem in which the dynamics are deterministic and simply pass earlier predictions on as inputs for later ones, which the source says in Section 5.3. That is the sense in which the theorem covers an autoregressive generator: the state is the prefix the model has emitted, and the expert is the target text.
- The theorem bounds the expected cost; it does not say that every generation of length $T$ is wrong at most $T^2\varepsilon$ times, and it does not say that the cost of a trained network attains the bound.
- The source's cost is bounded in the unit interval and its loss is the 0-1 loss against the expert, or a loss that upper bounds it; the theorem does not cover a task cost outside that interval.

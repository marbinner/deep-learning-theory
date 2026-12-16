---
type: definition
kind: quantity
summary: The coordinatewise absolute difference of the squares of the two factors of a diagonal linear network, whose limit is the asymptotic balancedness.
source: "[[papazov2024leveraging]]"
locator: "Section 3, Definition (Balancedness)"
uses: ["[[Diagonal linear network (definition)]]"]
models: ["[[Diagonal linear network]]"]
review: draft
---

For the diagonal linear network written as $c = a \odot q$ with factors $a, q \in \mathbb{R}^d$, the **balancedness** at time $t$ is the nonnegative vector

$$\Delta_t = |a_t^2 - q_t^2| \in \mathbb{R}_{\ge 0}^d,$$

taken coordinatewise, and its coordinatewise limit $\Delta_\infty = \lim_{t \to \infty} \Delta_t$ is the **asymptotic balancedness**. In the reparametrization $w_{\pm,t} = a_t \pm q_t$ it equals $\Delta_t = |w_{+,t} \odot w_{-,t}|$.

```quote
Notice that with the above definition we simply adapted the classical notion of balancedness for general linear neural networks[...]to our toy setting. In the case of gradient flow, a simple derivation shows that balancedness is a conserved quantity: i.e., ${\Delta}_{t}={\Delta}_{0}$ for all $t\geq 0$.
```

> [!notation]
> - $c$ — the predictor coefficient vector of the linear predictor.
> - $a_t$, $q_t$ — the two factors of the predictor coefficient vector at time $t$; [[papazov2024leveraging]] writes them `u_t` and `v_t`.
> - $\Delta_t$ — the balancedness at time $t$.
> - $\Delta_0$ — the balancedness at initialization.
> - $\Delta_\infty$ — the asymptotic balancedness of the diagonal linear network.

## Remarks

- Under gradient flow (zero momentum flow parameter) the balancedness is conserved, $\Delta_t = \Delta_0$ for all $t$ ([[papazov2024leveraging]], Section 3). Under momentum flow it changes along the trajectory, and its limit is the scale of the hyperbolic entropy in the implicit-bias characterizations of [[papazov2024leveraging]].
- [[Diagonal linear network (definition)]] writes the predictor coefficient vector as $w_+^2 - w_-^2$; the factorization $c = a \odot q$ is the same model after the linear change of variables $a = w_+ + w_-$, $q = w_+ - w_-$, up to the constant factor of $4$ in the balancedness. The notation of each statement follows its source.

---
type: assumption
summary: The score of the data distribution noised for any time is Lipschitz, with a constant that does not depend on the time.
axis: data
source: "[[chen2023sampling]]"
locator: "Assumption 1"
review: draft
---

In the notation of [[Denoising diffusion sampler (definition)]], for every time $\tau \ge 0$ the score $\nabla\log q_\tau$ of the data distribution noised for time $\tau$ is $\Lambda$-Lipschitz: for all $x$ and $x'$ in $\mathbb{R}^d$,

$$\lVert \nabla\log q_\tau(x) - \nabla\log q_\tau(x') \rVert \le \Lambda \lVert x - x' \rVert ,$$

with one constant $\Lambda \ge 1$ for every time.

```quote
For all $t\geq 0$, the score $\nabla\ln q_{t}$ is $L$-Lipschitz. [...] Assumption 1 is standard and has been used in the prior works [BMR22, LLT22].
```

> [!notation]
> - $\Lambda$ — the Lipschitz constant of the score of the noised data distribution, the same at every time.

## Remarks

- The source writes the Lipschitz constant as `L`; this note writes it as $\Lambda$, because $L$ is the depth of a network in the wiki's notation.
- The source says that a Lipschitz score entails that the data distribution has a density with respect to Lebesgue measure, so the condition excludes a distribution supported on a lower-dimensional set ([[chen2023sampling]], Section 1.1).
- The constant is one for all times. The result that uses it needs $\Lambda \ge 1$, which is the source's condition on `L` in its main theorem.
- The source says that even this assumption could be relaxed, along with other extensions such as the time-changed forward process, and that it keeps the simplest setting (Section 3.1).
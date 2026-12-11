---
type: definition
kind: property
aliases: [Error accumulation]
summary: The property of a sequential predictor that a per-step error rate measured on the target's own inputs produces an error of whole outputs much larger than that rate.
source: "[[ross2011reduction]]"
locator: "Section 1"
review: draft
---

A sequential predictor **compounds errors** when a mistake at one step is fed back as the input of the next, so that a per-step error rate $\varepsilon$, measured on the inputs that the target itself induces, produces an error at the level of whole outputs that is much larger than $\varepsilon$: the probability that an output of $T$ steps is exactly correct falls geometrically in $T$, and the expected cost of the output can exceed the target's by a term of order $T^2\varepsilon$. The predictor leaves the distribution of inputs on which its per-step error was measured, and the error of the generation grows with $T$ faster than the rate alone accounts for.

```quote
In particular, a classifier that makes a mistake with probability $\epsilon$ under the distribution of states/observations encountered by the expert can make as many as $T^{2}\epsilon$ mistakes in expectation over $T$-steps under the distribution of states the classifier itself induces (Ross and Bagnell, 2010). Intuitively this is because as soon as the learner makes a mistake, it may encounter completely different observations than those under expert demonstration, leading to a compounding of errors.
```

> [!notation]
> - $T$ — the horizon: the number of steps of a generation, or the number of tokens of a response.
> - $\varepsilon$ — the per-step error rate of the predictor, measured on the inputs that the target induces.

## Remarks

- The definition is the wiki's formulation. The source states the mechanism in words and the quadratic growth in its Theorem 2.1; the geometric fall of the probability of a correct generation is stated in [[bachmann2024pitfalls]] and is the second statement of [[Error accumulation in autoregressive generation]].
- The property is relative to the distribution on which the per-step rate is measured. A predictor can have a small error rate on the target's own inputs and a large one on its own, and that is exactly what the property describes.
- The source writes the horizon as `T` and the error rate as `ε`; this note uses the same letters.

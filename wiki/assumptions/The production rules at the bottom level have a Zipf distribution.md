---
type: assumption
summary: "The one nonuniform level of the Zipf random hierarchy model is the bottom level, whose production rules generate the input tokens."
axis: data
source: "[[cagnetta2025learning]]"
locator: "Section 4.1, first sentence; Section 5.1"
review: draft
---

In a [[Random hierarchy model with Zipf-distributed production rules|Zipf random hierarchy model]], the only level with nonuniform production-rule probabilities is the bottom level, the level-$1$ rules that generate the input tokens from the hidden features immediately above them; every higher level chooses its production rules uniformly.

```quote
When only level-$1$ production rules have a nonuniform distribution, it is convenient to factorise the contribution of these rules in the data probability:
```

## Remarks

- The source states the classification derivation for the bottom layer in Section 4.1, argues in Section 4.2 that the same variance balance applies when the nonuniform distribution is on an arbitrary level, and reports in Figure 2 that putting the Zipf law on the first instead of the last layer of a depth-two hierarchy gives a similar learning curve.
- The next-token derivation of Section 5.1 is stated for nonuniform production rules at the bottom layer.

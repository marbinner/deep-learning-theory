---
type: conjecture
summary: Stochastic gradient descent seeks out and trains a subset of well-initialized weights, so that dense networks are easier to train because they contain more candidate winning tickets.
status: open
provenance: published
source: "[[frankle2019lottery]]"
locator: "Section 5"
uses: ["[[Winning ticket]]"]
about: ["[[Lottery ticket hypothesis]]"]
review: draft
---

Stochastic gradient descent seeks out and trains a subset of well-initialized weights. Dense, randomly initialized networks are easier to train than the sparse networks that result from pruning because there are more possible subnetworks from which training might recover a [[Winning ticket|winning ticket]].

## Remarks

- The authors call this an untested conjecture and say explicitly that they do not empirically show it. It is distinct from the [[Every dense network contains a winning ticket|lottery ticket hypothesis]], which asserts existence rather than a property of the optimizer.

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

Stochastic gradient descent seeks out and trains a well-initialized subnetwork. Overparameterized, randomly initialized networks are easier to train than sparse networks because they have more combinations of subnetworks that are potential [[Winning ticket|winning tickets]].

```quote
We conjecture (but do not empirically show) that
SGD seeks out and trains a well-initialized subnetwork. By this
logic, overparameterized networks are easier to train because they have more
combinations of subnetworks that are potential
winning tickets.
```

## Remarks

- The authors state this conjecture twice: in Section 1, where they write that "SGD seeks out and trains a subset of well-initialized weights" and that dense networks are easier to train than pruned ones "because there are more possible subnetworks from which training might recover a winning ticket", and in Section 5, quoted above, where they say explicitly that they conjecture it but do not empirically show it. It is distinct from the [[Every dense network contains a winning ticket|lottery ticket hypothesis]], which asserts existence rather than a property of the optimizer.

---
type: definition
kind: object
summary: The set of functions from the input space to the label space from which a learning algorithm chooses the function it returns.
axis: [architecture]
source: "[[vonluxburg2008statistical]]"
locator: "Section 2.2, The formal setup"
review: draft
---

A **hypothesis class** (or function class) $\mathcal{F}$ is a set of functions from the input space $\mathcal{X}$ to the label space $\mathcal{Y}$ of a [[Supervised learning problem|supervised learning problem]]; it is the set from which the learning algorithm chooses the function it returns.

```quote
One aspect we have left open so far is what kind of functions $f$ to consider. To formalize this, we consider some underlying space $\mathcal{F}$ of functions which map $\mathcal{X}$ to $\mathcal{Y}$. This is the space of functions from which we want to choose our solution.
```

## Remarks

- The source also considers the class of *all* functions from the input space to the label space, and uses it to show that empirical risk minimization can fail. That class is a hypothesis class like any other.
- The class may be given explicitly, as the linear predictors with a fixed input dimension or the networks of a fixed architecture, or it may exist only implicitly through the algorithm that searches it. The survey notes both cases.
- A class of functions is a condition on the `architecture` part of the setup, in the sense in which the wiki uses that word: it is the function class that the model can compute. A result about a particular family of networks names the definition of that family as well.

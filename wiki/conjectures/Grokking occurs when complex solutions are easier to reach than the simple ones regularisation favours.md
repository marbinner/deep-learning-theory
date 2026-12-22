---
type: conjecture
status: open
summary: Training on error plus complexity first finds an accessible complex solution that fits without generalising, and regularisation then slowly leads to a simple one that generalises.
provenance: published
source: "[[miller2023grokking]]"
locator: "Section 3, Assumption 1, Mechanism 1 and Corollary 1"
independent-of: [architecture]
explains: ["[[Grokking]]"]
about: ["[[Grokking]]"]
review: draft
---

Suppose that training minimises an error plus a complexity penalty, and that among solutions with low error the simplest generalise best. If complex solutions with low error are easy to reach from the usual initialization and simple ones are not, the model first finds a complex solution, which fits the training set and does not generalise. If a path of non-increasing loss leads from there to a simple solution, regularisation moves the model slowly along it. The validation error then falls late, which is [[grokking]].

The mechanism is not tied to an architecture. The authors believe that it could be sufficient in neural networks and may be dominant in the other models they study. They do not claim that it is the only route to grokking.

```quote
If the low error, high complexity (LEHC) weight space is readily accessible from typical initialisation but the low error, low complexity (LELC) weight space is not, models will quickly find a low error solution which does not generalise. Given a path between LEHC and LELC regions which has non-increasing loss, solutions in regions of LEHC will slowly be guided toward regions of LELC due to regularisation. This causes an eventual decrease in validation error, which we see as grokking. [...] We do not claim that this is an exclusive route to the grokking phenomenon. [...] However, we believe it could be a sufficient mechanism there. In addition, it may be the dominant mechanism in the non-neural network cases we present. [...] The phenomenon of grokking should be model agnostic.
```

## Remarks

- **Strength.** The authors claim a possible, perhaps sufficient mechanism. It needs an explicit complexity term, and they grant that neural networks can grok without one. That simple solutions generalise better is assumed (Assumption 1). This wiki's reading: it can fail when there are few training examples, if complexity is taken to be the norm needed for given logits; see [[A transformer that generalises falls back to low test accuracy on a small subset, at a size that weight decay does not move]].
- **A stronger version.** [[demoss2024complexity]] (Section 6) suggest that a "complexity phase transition is the central mechanism driving the grokking phenomenon", and measure complexity by how far the weights can be compressed. They regard a small weight norm as one of several ways for a network to be simple, and as insufficient as an explanation. The statement above does not go that far.
- **What would speak against it.** With a complexity term in the objective: a model that groks while its complexity rises after the training set is fitted; or a model that starts at a complex solution with low error, has such a path to a simple one, and does not generalise. The claim is only as sharp as the measure of complexity, which it leaves open.
- **Neighbours.** Two other explanations are special cases. In [[Grokking occurs when a slowly learned generalising circuit is more norm-efficient than the memorising one]] complexity is the parameter norm needed for given logits. In [[With weight decay the grokking delay is the time of a slow drift to smaller norm along solutions that already fit]] it is the squared norm of the parameters. The authors read [[Grokking comes from a weight norm that starts too high and has to fall to a critical value]] in the same way (Appendix G). Evidence for one of these is evidence for this one only if its measure of complexity is accepted.
- It is the only one of these explanations that was stated for Gaussian processes, where there are no weights and no circuits.

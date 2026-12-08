---
type: result
summary: For the small vision networks, preserving the signs of a winning ticket's kept weights improves reinitialization, and the reshuffle and signed-constant variants train as well as rewinding.
rigor: empirical
provenance: published
source: "[[zhou2019deconstructing]]"
locator: "Sections 3 and 6"
uses: ["[[Winning ticket]]", "[[Iterative magnitude pruning]]"]
supports: ["[[Winning tickets lose their advantage when reinitialized]]"]
about: ["[[Lottery ticket hypothesis]]"]
review: draft
---

On a fully connected network for MNIST and Conv-2/4/6 for CIFAR-10, with the large-final mask and [[Iterative magnitude pruning|iterative pruning]], reinitializing the kept weights of a [[Winning ticket|winning ticket]] while preserving the sign of each original initial weight improves training over reinitialization without the signs. The reshuffle and signed-constant variants with the original signs train as well as rewinding to the original initialization. The authors conclude that the sign of the initial weights, and not their magnitude, is the part of the initialization that matters in these networks.

## Method

The experiments follow the original lottery ticket procedure and use the large-final mask criterion: keep the weights with the largest final magnitude, prune the rest, and reset the kept weights. The variants are reinitializing the kept weights from the original distribution, reshuffling the kept initial values within a layer, and setting them to a signed constant. Each variant is run with and without preserving the sign of each weight's original initialization. The networks and training hyperparameters are those of the original lottery ticket experiments.

## Remarks

The source says this suggests that the basin of attraction of a winning ticket is large: an optimizer works anywhere in the correct sign quadrant but has difficulty crossing the barrier between signs. The result does not say that signs suffice for larger networks or other architectures.

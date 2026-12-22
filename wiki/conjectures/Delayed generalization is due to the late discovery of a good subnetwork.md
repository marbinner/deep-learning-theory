---
type: conjecture
status: open
summary: In grokking, test accuracy rises late because the network finds late a subnetwork whose structure suits the task; a smaller weight norm and sparsity are not enough to explain it.
provenance: published
source: "[[minegishi2023bridging]]"
locator: "Sections 4 to 6 and Appendix H"
models: ["[[Modular arithmetic tasks]]", "[[Sparse parity]]"]
architectures: ["[[Multilayer perceptron]]", "[[Transformers]]"]
explains: ["[[Grokking]]"]
about: ["[[Grokking]]"]
review: draft
---

In [[grokking]], test accuracy rises late because the network discovers a good subnetwork late: a set of connections whose structure suits the task.

- A smaller weight norm or sparsity alone does not explain the rise, and structure is the more important factor. The weight norm falls as a result of finding the structure.
- In the authors' experiments, which train with [[AdamW]], weight decay seems to act by exploring structures and not by reducing the weights. It is essential for uncovering the good subnetwork and is redundant once that is found.

```quote
This result demonstrates that generalization can be achieved solely through structural exploration without updating the weights, thereby strengthening our claim that delayed generalization occurs due to the discovery of a good structure. [...] good structure is a more important factor in explaining grokking than the weight norm and sparsity [...] rather than simply reducing weight norms, the network discovers good structure (subnetwork), resulting in the reduction of weight norms. [...] which suggests that weight decay contributes not to reducing weight but to exploring good structure. [...] weight decay is essential for uncovering good subnetworks but becomes redundant after their discovery.
```

## Remarks

- **Strength.** The claim about the cause is comparative: structure matters more than norm and sparsity. The authors do not say that a late discovery is necessary for grokking in general, and give no account of why the discovery is late. They train on modular arithmetic for the most part, and also on polynomial regression, sparse parity and MNIST (Section 3.2, Appendix B).
- **What counts as structure.** It is measured by how much the mask of the largest weights changes between epochs, by properties of the network as a graph and, on modular addition, by how periodic the weights are (Sections 5.1 and 5.2). A good subnetwork is recognised by its generalising, so the claim can only be tested where the structure is measured in some other way.
- **What would speak against it.** A subnetwork taken before generalization that removes the delay as well; a dense network at the initial norm of the subnetwork that generalises as early; or a delay of the same length in a network that has the structure from the start.
- **The claim about weight decay is the weaker one.** It is made for the authors' own setup. Generalization late in training is also seen without any weight decay, in [[Grokking on modular arithmetic without explicit regularization]] and, with a numerically stable loss, in [[Softmax Collapse stops grokking in float32 cross-entropy training without weight decay]]. Read as a claim about all training, it would conflict with both. The authors' own search over masks, which starts from a memorising network and uses no weight decay, reaches a test accuracy of 0.92 (Section 5.3, Table 1).
- **Neighbours.** It competes with the accounts by the total norm, [[Grokking comes from a weight norm that starts too high and has to fall to a critical value]] and [[With weight decay the grokking delay is the time of a slow drift to smaller norm along solutions that already fit]], for which the fall of the norm comes first and generalization follows. It is close to [[On algorithmic tasks test accuracy waits for a structured representation that fitting the training set does not need]], which looks at the representation and not at the connections. [[Grokking occurs when a slowly learned generalising circuit is more norm-efficient than the memorising one]] also has a structure that appears late, and adds why training comes to prefer it.
- The background is the [[lottery ticket hypothesis]], which is about trainable sparse subnetworks of a dense network at its initialization.

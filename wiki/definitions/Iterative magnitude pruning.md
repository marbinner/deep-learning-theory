---
type: definition
kind: procedure
summary: A procedure that repeatedly trains a network, removes the smallest-magnitude remaining weights, and resets the survivors to their initialization.
axis: algorithm
source: "[[frankle2019lottery]]"
locator: "Section 1 and Appendix B"
review: draft
---

**Iterative magnitude pruning** with resetting finds a [[Winning ticket|winning ticket]] in $r$ rounds. Start with the dense network $f(x;\theta_0)$ and a mask $\mu$ of ones. In each round, train the masked network $f(x;\mu\odot\theta_0)$ for a fixed number of iterations; prune a fraction $q$ of the remaining weights with the smallest magnitude, updating $\mu$; and reset every surviving weight to its value in $\theta_0$. The next round starts from the updated mask and the original initialization. After the last round, the network $f(x;\mu\odot\theta_0)$ is the candidate winning ticket.

> [!notation]
> - $r$ — the number of pruning rounds.
> - $q$ — the fraction of the remaining weights that each round prunes.

## Remarks

- The source prunes each layer separately at the same rate in LeNet and the Conv-2/4/6 networks, and prunes the lowest-magnitude weights globally across the convolutional layers in VGG-19 and ResNet-18 ([[frankle2019lottery]], Section 4).
- A one-shot variant trains once, prunes to the target size, and resets. The source reports that iterative pruning finds smaller winning tickets than one-shot pruning ([[frankle2019lottery]], Section 2).
- Later work generalizes the procedure to rewind the surviving weights to an early training step $k$ rather than to initialization ([[frankle2020linear]], Algorithm 2).

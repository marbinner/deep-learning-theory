---
type: definition
kind: procedure
summary: A procedure that repeatedly trains a network, removes the smallest-magnitude remaining weights, and resets the survivors to their initialization.
axis: algorithm
source: "[[frankle2019lottery]]"
locator: "Section 1 and Appendix B"
review: draft
---

**Iterative magnitude pruning** with resetting uncovers candidate subnetworks that the source designates [[Winning ticket|winning tickets]], in $r$ rounds. Start with the dense network $f(x;\theta_0)$ and a mask $\mu$ of ones. In each round, train the masked network $f(x;\mu\odot\theta_0)$ for a fixed number of iterations; prune the weights with the smallest magnitude — globally across the convolutional layers, or within each layer at the same rate in the fully connected networks, as the source does for each architecture — updating $\mu$; and reset every surviving weight to its value in $\theta_0$. The next round starts from the updated mask and the original initialization. After the last round, the network $f(x;\mu\odot\theta_0)$ is the candidate winning ticket.

```quote
Randomly initialize a neural network $f(x;m\odot\theta)$ where $\theta=\theta_{0}$ and $m=1^{|\theta|}$ is a mask. [...]
Train the network for $j$ iterations, reaching parameters $m\odot\theta_{j}$. [...]
Prune $s\%$ of the parameters, creating an updated mask $m^{\prime}$ where $P_{m^{\prime}}=(P_{m}-s)\%$. [...]
Reset the weights of the remaining portion of the network to their values in $\theta_{0}$. That is, let $\theta=\theta_{0}$. [...]
Let $m=m^{\prime}$ and repeat steps 2 through 4 until a sufficiently pruned network has been obtained.
```

> [!notation]
> - $r$ — the number of pruning rounds.

## Remarks

- The source prunes each layer separately at the same rate in LeNet and the Conv-2/4/6 networks, and prunes the lowest-magnitude weights globally across the convolutional layers in VGG-19 and ResNet-18 ([[frankle2019lottery]], Section 4); in LeNet the output layer is pruned at half the rate of the rest of the network ([[frankle2019lottery]], Section 2; Appendix G), and in the Conv-2/4/6 networks convolutional and fully connected layers are pruned at different rates ([[frankle2019lottery]], Appendix H.1).
- A one-shot variant trains once, prunes to the target size, and resets. The source reports that iterative pruning finds smaller winning tickets than one-shot pruning ([[frankle2019lottery]], Section 2).
- Later work defines iterative magnitude pruning as a procedure that trains the network, prunes the lowest-magnitude weights globally, and rewinds the surviving weights to their values at an early training step $k$ rather than to initialization ([[frankle2020linear]], Section 4.2 and Algorithm 2); this note's procedure resets to the initialization after every round.
- The source states two strategies for the iterative experiment. Strategy 1, "iterative pruning with resetting", resets the weights to their initial values after each pruning round; Strategy 2, "iterative pruning with continued training", retrains from the already-trained weights after each round and resets once, at the end. The strategy this definition describes resets after every round, as Strategy 1 does; the source reports that Strategy 1 keeps higher validation accuracy and faster early-stopping times to smaller network sizes than Strategy 2 ([[frankle2019lottery]], Appendix B).

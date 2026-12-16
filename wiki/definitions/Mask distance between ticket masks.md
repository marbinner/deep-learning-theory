---
type: definition
kind: quantity
summary: "The Hamming distance between two binary channel-pruning masks of the same dense network: the number of channels kept by one and pruned by the other."
source: "[[you2020drawing]]"
locator: "Section 3.3"
review: draft
---

Let $\mu$ and $\mu'$ be two **ticket masks** of the same dense network: binary vectors with one entry per channel, one for a channel that the mask keeps and zero for a channel that it prunes. The **mask distance** between them is their Hamming distance,

$$\delta(\mu, \mu') = \bigl\lvert \{ j : \mu_j \neq \mu'_j \} \bigr\rvert,$$

the number of channels on which the two masks disagree. The source computes each mask at an epoch by pruning the channels with the smallest batch-normalization scaling factors to a fixed ratio ([[Channel pruning by batch-normalization scaling factors]]), and for visualization it normalizes the distances between all pairs of epochs to the interval $[0,1]$.

```quote
Distance between Ticket Masks.
For each time of pruning, we define a binary mask of the drawn ticket (pruned subnetwork) w.r.t. the full dense network. We follow (Liu et al., 2017) to consider the scaling factor $r$ in batch normalization (BN) layers as indicators of the corresponding channels’ significance. Given a target pruning ratio $p$, we then prune the channels with top $p$-percentage smallest $r$ values. Denote the pruned channels as 0 while the kept ones as 1, the original network can be mapped into a binary “ticket mask”. For any two sub-networks pruned from the same dense model, we calculate their mask distance via the Hamming distance between their two ticket masks.
```

> [!notation]
> - $\mu$ — a ticket mask: a binary vector with one entry per channel, one for a kept channel and zero for a pruned one; $\mu'$ is a second ticket mask.
> - $\delta$ — the mask distance: the Hamming distance between two ticket masks.

## Remarks

- The source does not give the distance a symbol; $\delta$ is introduced here.
- The source computes the masks from the scaling factors `r` of batch-normalization layers (the wiki's $\gamma_j$ in [[Batch normalization]]) at a target pruning ratio it writes `p`. Its visualization normalizes the pairwise distances linearly to $[0,1]$, and its detection threshold is on that normalized scale (Section 3.3).

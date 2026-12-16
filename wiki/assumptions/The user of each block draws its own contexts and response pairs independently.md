---
type: assumption
summary: Within a block of examples, one user is drawn once, and the block's contexts, response pairs and choices are independent draws from distributions conditioned on that user, so the blocks of the dataset are independent of each other.
axis: data
source: "[[barreto2025capturing]]"
locator: "Section 2"
implies: ["[[Training set drawn independently from the data distribution]]"]
review: draft
---

The dataset is a union of blocks, one per user: a user is drawn once per block, and within a block the $n$ contexts, the two responses of each context and the choice on each pair are independent draws from distributions that are conditioned on that block's user. The blocks are then independent of one another, because each draws its user afresh, while the examples within a block are not independent of each other unconditionally: they all share the same user. This is the sampling under which [[barreto2025capturing]] prove their bounds, and it is what makes the dataset non-i.i.d. at the level of single examples while remaining tractable at the level of blocks.

> [!notation]
> - $h$ — a user of the population: the judge whose preference a label records.

```quote
First, a user is sampled, $h\sim\mathcal{D}_{\mathcal{H}}$. Second, $n$ contexts are sampled, $(x_{i})_{i=1}^{n}\sim(\mathcal{D}^{h}_{\mathcal{X}})^{n}$. Third, for each context $x_{i}$, two responses are sampled, $y_{i},y^{\prime}_{i}\sim(\mathcal{D}^{h,x_{i}}_{\mathcal{Y}})^{2}$ . We then show each of the $n$ resulting tuples $(x_{i},y_{i},y^{\prime}_{i})$ to $h$, who ranks them by sampling $z\sim\mathcal{D}^{h,x_{i},y_{i},y^{\prime}_{i}}_{\mathcal{Z}}$ [...] This entire process is repeated $m$ times, resulting in the dataset $S_{0}\coloneq\{(x_{i},y_{i},y^{\prime}_{i},z_{i})\}_{i=1}^{mn}$.
```

## Remarks

- The condition is the block structure of the sampling, not the identity of the users: the users may be drawn from any distribution over the population, and the responses of one pair may depend on the context and on the user. What the condition fixes is that within a block everything is conditioned on the one user of the block, and across blocks nothing is shared.
- It implies [[Training set drawn independently from the data distribution]] only at the level of blocks: the block statistics are i.i.d. draws, while the single examples are not, which is why the source calls the data "not identically and independently distributed (i.i.d.)" and proves its bound over blocks with Bernstein's inequality. The source writes the number of blocks as `m` and the number of examples per block as `n`; this note speaks of blocks in words and of $n$ examples per block, the wiki's $n$ for the number of training examples of one block.
- A weaker condition on the same part of the setup would allow the users to be drawn without replacement from a finite population, or the responses to be shared across blocks; neither is assumed here.
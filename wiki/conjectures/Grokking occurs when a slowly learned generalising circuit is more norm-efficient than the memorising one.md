---
type: conjecture
status: open
summary: A network with weight decay groks if a generalising circuit is learned more slowly than a memorising one but needs less parameter norm for the same training loss, so that norm moves to it late.
provenance: published
source: "[[varma2023explaining]]"
locator: "Sections 1, 3, 4.1 and 7"
assumes: ["[[Cross-entropy loss]]", "[[Weight decay (definition)]]"]
explains: ["[[Grokking]]"]
about: ["[[Grokking]]"]
review: draft
---

A circuit is a mechanism inside a network that maps inputs to outputs. A network trained on the [[cross-entropy loss]] with [[Weight decay (definition)|weight decay]] [[Grokking|groks]] if three things hold together.

1. A memorising and a generalising family of circuits both fit the training set, only the second does well on test data, and no circuits lie in between.
2. The generalising family is more efficient: it reaches the same training loss with less parameter norm.
3. The generalising family is learned more slowly.

The memorising circuit then fits first. Weight decay favours the efficient circuit, so norm moves to the generalising one, and test performance rises late. More training examples make memorising circuits less efficient and leave generalising ones unchanged. Well below a critical number of examples, which does not depend on the strength of weight decay, there is no grokking.

```quote
We demonstrate the sufficiency of three ingredients for grokking through a constructed simulation [...] There are two families of circuits that achieve good training performance: a memorising family $C_{\text{mem}}\,$with poor test performance, and a generalising family $C_{\text{gen}}\,$with good test performance. [...] $C_{\text{gen}}\,$is more “efficient” than $C_{\text{mem}}\,$, that is, it can produce equivalent cross-entropy loss on the training set with a lower parameter norm. [...] $C_{\text{gen}}\,$is learned more slowly than $C_{\text{mem}}\,$, such that during early phases of training $C_{\text{mem}}\,$is stronger than $C_{\text{gen}}\,$. [...] our theory predicts that $D_{\textrm{crit}}$ should not change as a function of weight decay. [...] our explanation relies on there being no circuits in between the two clusters.
```

## Remarks

- **Strength.** The authors claim that the three conditions together are sufficient, and show this in a constructed example with two fixed circuits. They do not claim that they are necessary. Because grokking also occurs without weight decay they call the explanation incomplete, and say that it is "at least one part of the true explanation when weight decay is present" (Section 7). That the implicit regularisation of gradient descent can take the place of weight decay is a speculation of theirs.
- **What would speak against it.** Against sufficiency: a network with weight decay that meets all three conditions and shows no delay. Against the prediction: a critical number of examples that moves with the strength of weight decay. A network with weight decay that groks although its generalising circuit needs more norm for the same logits would show that efficiency is not the cause there.
- **What it takes from another paper.** The idea that regularisation favours a simpler generalising solution is in [[nanda2023progress]], Appendix E: memorising grows more complex with the training set, generalising does not, and "generalization will have smaller weights holding train loss fixed". Measuring it as parameter norm per logit, and the critical size, are from [[varma2023explaining]].
- **Disagreement about the second condition.** [[kumar2023grokking]] (Appendix Section 9) find the first and the third in their own account too and reject the second: in their modular arithmetic and polynomial regression tasks the generalising solution has a larger parameter norm than the solution the network started in. They train without weight decay and compare norms of whole networks, not norms at equal logits, so the two claims are not about the same quantity.
- **Tension about weight decay.** With modulus 53, [[nanda2023progress]] (Appendix C.2) see no generalization at weight decay 1 and grokking at 5, and speculate that a smaller memorising solution needs more weight decay before the generalising one is favoured. According to the explanation above, the strength should change the speed and not which circuit is favoured.
- **Neighbours.** [[Grokking occurs when complex solutions are easier to reach than the simple ones regularisation favours]] is the general form; this is the case in which complexity is parameter norm at a given logit. [[Grokking comes from a weight norm that starts too high and has to fall to a critical value]] and [[With weight decay the grokking delay is the time of a slow drift to smaller norm along solutions that already fit]] are about the total norm of the network. Here it is the norm that each circuit needs. Why the generalising circuit is slow is left open.

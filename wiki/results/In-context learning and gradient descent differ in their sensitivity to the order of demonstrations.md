---
type: result
summary: An algorithm equivalent to in-context learning must share its order sensitivity; batch gradient descent is order-stable, and in-context learning is far more order-sensitive in pretrained models.
rigor: empirical
provenance: published
source: "[[shen2023]]"
locator: "Sections 4 and 4.1, Definition 1, Theorem 1 (Section 4), Figure 4, Section 5, Appendix A"
about: ["[[In-context learning]]", "[[Distinguishing inference algorithms in context]]"]
assumes: ["[[Causal language modeling on natural text]]"]
unreported: [target, initialization, algorithm]
architectures: ["[[Transformers]]"]
review: draft
---

Call an update algorithm equivalent to in-context learning when, for a pretrained model and the demonstrations of a well-defined task, feeding the demonstrations in the prompt gives the same prediction as running the algorithm on them and then prompting without them, for every test input (Definition 1 of [[shen2023]]). The paper proves (Theorem 1) that any such algorithm has exactly the order sensitivity of in-context learning: for every test input of the task, the difference between the predictions on two orders of the demonstrations is the same for the algorithm as for in-context learning. Gradient descent over a batch is order-stable — its update is the average gradient, which does not depend on the order — so equivalence would force in-context learning to be order-stable too. It is not: on LLaMa-7B with AGNews, the standard deviation of the output probabilities over the vocabulary across ten orders of eight demonstrations is much larger for in-context learning than for GD, SGD and Adam, and the sensitivity of the gradient-based algorithms diminishes as their training progresses (Figure 4, Appendix A). The same gap appears on [[Qwen-7B]] and GPT-J. The paper also finds that in-context learning and every gradient-based variant of it — fine-tuning the whole model or of intuitive sub-models — produce different output distributions on four datasets, measured by accuracy, token overlap and overlap cosine similarity (Section 5).

```quote
First, ICL exhibits a much more pronounced data order sensitivity than the three GD-based algorithms. Second, as GD training progresses, its sensitivity diminishes. And third, this happens with both GD and $\widehat{\text{GD}}$. Overall, these findings underscore distinct behaviors of ICL and GD-based algorithms with respect to data order. This suggests a disparity between ICL and GD, as shown in Theorem 1.
```

## Method

Empirical. [[shen2023]] measure order sensitivity as the standard deviation of the output probabilities over the vocabulary across $10$ random orders of $8$ demonstrations on LLaMa-7B with AGNews (with batch-size ablations at 1, 2 and 4 in Appendix A), comparing in-context learning with GD, SGD and Adam fine-tuned on the same demonstrations for 200 epochs at learning rates from $10^{-5}$ to $5\cdot 10^{-4}$, evaluated every 20 epochs (Appendix A). The output-distribution comparison of Section 5 uses the same demonstrations for in-context learning and for fine-tuning, on AGNews, CB, SST-2 and RTE, with three seeds.

## Remarks

- The theorem is conditional: it says that an algorithm equivalent to in-context learning inherits its order sensitivity. The empirical part says that in-context learning is not order-stable on the models and datasets tested, so on those the equivalence fails; the paper notes that its conclusions may change with notable technological shifts, for example in the architecture of language models (Section 4.1).
- The order sensitivity of in-context learning was established in earlier work (Lu et al., 2022; Hahn and Goyal, 2023), which the paper cites; its own measurement adds the comparison with the gradient-based algorithms.
- The paper argues separately that the settings of the gradient-descent accounts — models trained with an in-context learning objective, hand-constructed sparse weights — differ from how language models are pretrained (Section 3), and that the in-context learning ability of GPT-J develops and is retained while the parameters keep changing, so no single set of weights underlies it (Section 3.2 and Appendix B).
- The paper argues that the constructions and experiments of the gradient-descent accounts — models trained with an in-context learning objective, hand-constructed sparse weights — establish that Transformers can implement such algorithms, and not that real-world models pretrained on natural data develop this ability (Section 6); it leaves the equivalence between in-context learning and gradient descent an open hypothesis, and says a more reasonable version might restrict the target task's distributional properties or the number of demonstrations (Abstract, Section 7). The in-context learning ability of GPT-J develops and is retained while the parameters keep changing, so no single set of weights underlies it (Section 3.2 and Appendix B).
- On [[Distinguishing inference algorithms in context]]: Theorem 1 and the order-sensitivity measurements on LLaMa-7B, Qwen-7B and GPT-J with AGNews rule out order-stable update algorithms — batch gradient descent among the problem's candidates — as equivalent to in-context learning in these pretrained models, since in-context learning is measured to be far more sensitive to the order of the demonstrations than GD, SGD and Adam.

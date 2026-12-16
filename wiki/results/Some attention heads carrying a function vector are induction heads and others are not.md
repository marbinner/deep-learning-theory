---
type: result
summary: "In GPT-J, three of the ten attention heads with highest average indirect effect in function-vector extraction have high prefix-matching scores, while other high-effect heads do not."
rigor: empirical
provenance: published
source: "[[todd2024function]]"
locator: "Section 2.3 and Appendix H, Figure 25"
assumes: ["[[Function vector]]", "[[In-context prompts for a task]]", "[[Next-token prediction on text]]", "[[Autoregressive next-token objective]]"]
unreported: [initialization]
models: []
architectures: ["[[Transformers]]"]
about: ["[[Function vectors]]"]
review: draft
---

The small set of attention heads whose task-conditioned mean outputs form a [[Function vector|function vector]] (the top ten by average indirect effect in GPT-J) overlaps only partly with [[Induction head|induction heads]]. Three of the ten—heads 8-1, 12-10 and 24-6, written as layer-head index—have high prefix-matching scores of 0.49, 0.56 and 0.31, and the paper reports that several other heads with high average indirect effect do not have a high prefix-matching score, while some heads with high prefix-matching score are not among the top ten. On few-shot in-context prompts, the top heads attend most strongly to the output tokens of the in-context examples, a pattern that resembles prefix-matching but is not reproduced on sequences of repeated random tokens for every head in the set.

```quote
We find that three of the heads out of those with the top 10 highest AIEs (Figure 25) also have high prefix-matching scores. In terms of “Layer-Head Index”, these are heads 8-1, 12-10, and 24-6, with prefix-matching scores of 0.49, 0.56, and 0.31, respectively.
```

## Method

The set of heads is the one selected by average indirect effect in Section 2.3: for each attention head, the mean task-conditioned output replaces its activation on prompts with shuffled labels, and the change in probability of the correct answer is averaged over tasks and prompts. The prefix-matching score follows the procedure of Olsson et al. (2022) and Wang et al. (2022a): the average attention weight on a token B in a sequence of the form A, B, …, A of repeated random tokens. Both scores are computed for every head in GPT-J and compared in Figure 25 (Appendix H). Attention weights of the selected heads on few-shot prompts are shown for the six representative tasks in Figure 3b and Figures 23–24.

## Remarks

The paper suggests that induction heads play a role in the formation of function vectors, but that other heads also contribute relevant information that may not be induction heads of the kind observed by Olsson et al. (2022). The prefix-matching test is on sequences of repeated random tokens, whereas the selection uses the task prompts; the two scores need not agree. The paper does not report how the models were initialized; its Table 1 gives their sizes and training-token counts and cites earlier papers for their pretraining.

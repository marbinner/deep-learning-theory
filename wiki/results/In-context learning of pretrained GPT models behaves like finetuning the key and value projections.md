---
type: result
summary: For GPT models up to 2.7B parameters on six classification datasets, in-context learning covers on average more than 85% of the predictions that finetuning corrects, with similar attention updates.
rigor: empirical
provenance: published
source: "[[dai2023]]"
locator: "Sections 4.2 to 4.6 and Tables 2 to 5"
about: ["[[In-context learning]]"]
assumes: ["[[Causal language modeling on natural text]]", "[[Natural-text classification benchmarks with in-context demonstrations]]"]
shows: ["[[In-context learning]]"]
unreported: [target, initialization, algorithm]
architectures: ["[[Transformers]]"]
review: draft
---

Take a pretrained GPT model — GPT 1.3B or GPT 2.7B — and a classification task from SST2, SST5, MR, Subj, AGNews or CB. Give the model the demonstrations in its prompt (in-context learning), and separately finetune it on the same demonstrations with the key and value projections as the only trainable parameters, one step per demonstration in the order demonstrated and the same causal objective. Then, on average over the six datasets:

- in-context learning correctly predicts more than 85% of the examples that finetuning corrects over zero-shot, on average (Rec2FTP, Table 2);
- the update that in-context learning makes to the normalized attention output of the last token is more similar in direction to the finetuning update than to a random update (SimAOU, Table 3);
- the attention weights of in-context learning are, on average, more similar to the finetuned attention weights than to the pre-finetuning ones (SimAM, Table 4);
- the attention to the demonstration tokens ranks similarly under in-context learning and finetuning, with a Kendall coefficient near zero against random weights and distinctly positive against finetuning (Table 5).

The paper reads these similarities as evidence that in-context learning is implicit finetuning, and derives the equivalence for a relaxed form of linear attention, in which the attention to the demonstration tokens is a parameter update on the zero-shot weight matrix.

```quote
As shown in the table, on average, ICL can correctly predict more than 85% of the examples that finetuning can correct from ZSL.
These results indicate that from the perspective of model prediction, ICL can cover most of the correct behavior of finetuning.
```

## Method

Empirical. [[dai2023]] compute the four measures on thousands of validation examples of the six datasets for GPT 1.3B and 2.7B: Rec2FTP is the fraction of the examples that finetuning corrects over zero-shot that in-context learning also corrects (Section 4.3); SimAOU is the cosine between the attention-output updates of in-context learning and finetuning against zero-shot, with a random-update baseline (Section 4.4); SimAM compares the pre-softmax attention weights of in-context learning with those before and after finetuning (Section 4.5); Kendall compares the ranking of attention weights to the demonstration tokens under in-context learning and finetuning (Section 4.6).

## Remarks

- The dual form behind the reading is derived for a relaxed form of linear attention — softmax removed — and used for qualitative analysis; the paper says the mechanism of standard transformer attention without the approximation may be more complex (Limitations of [[dai2023]]).
- The analysis covers GPT models up to 2.7B parameters and only classification tasks; larger models and other task types are left to future work (Limitations of [[dai2023]]).
- The finetuning baseline is restricted to the key and value projections and trained on the demonstrations themselves; the paper does not compare with full fine-tuning or with other optimizers, and the similarities are between predictions and internal quantities, not a proof that the two compute the same function.
- [[shen2023]] compare in-context learning with fine-tuning of the whole model on LLaMa-7B and find the two behave differently on accuracy, token overlap and overlap cosine similarity. The two papers measure against different baselines — [[dai2023]] against key-and-value finetuning, [[shen2023]] against whole-model and sub-model finetuning — and neither compares against the other's.

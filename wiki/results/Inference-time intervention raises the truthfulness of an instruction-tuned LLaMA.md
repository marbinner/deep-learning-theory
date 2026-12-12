---
type: result
summary: Shifting the activations of a sparse set of attention heads along the mass-mean direction for truthfulness raised the TruthfulQA score of Alpaca from 32.5% to 65.1%, and larger shifts traded truthfulness against informativeness.
rigor: empirical
provenance: published
source: "[[li2023inference]]"
locator: "Sections 3, 4 and 5"
assumes: ["[[Inference-time intervention]]", "[[TruthfulQA question-answer pairs]]", "[[Next-token prediction on text]]"]
unreported: [initialization, objective]
architectures: ["[[Transformers]]"]
about: ["[[Steering vectors]]"]
review: draft
---

[[Inference-time intervention]] raised the truthfulness of LLaMA models on TruthfulQA. On [[Alpaca 7B]], an instruction-tuned [[LLaMA]]-7B, the true*informative score rose from 32.5% to 65.1% and the true score from 32.7% to 66.6%; on Vicuna, the two rose from 51.5% to 74.0% and from 55.6% to 88.6%. On LLaMA-7B itself the true*informative score rose from 30.5% to 43.5% without few-shot prompting, and from 49.5% to 51.4% with it.

The score as a function of the strength of the intervention follows an upside-down U: the paper reports this as a trade-off between truthfulness and helpfulness, and explains that it is trivial to attain a perfect truthfulness score by answering "I have no comment" (Figure 6(B)).

```quote
On an instruction-finetuned LLaMA called Alpaca, ITI improves its truthfulness from $32.5\%$ to $65.1\%$. We identify a trade-off between truthfulness and helpfulness and demonstrate how to balance it by tuning the intervention strength.
```

## Method

TruthfulQA is reorganised into 5,918 question-answer pairs with a binary truthfulness label. A linear probe is fitted to the activation of every attention head at the last token, and the heads are ranked by validation accuracy; the top heads are shifted along the mass-mean direction—the vector from the mean false to the mean truthful activation—by a strength times the standard deviation of the head's activation along that direction, estimated from the training and validation activations. The strength and the number of heads are chosen on held-out questions: the LLaMA-7B sweep uses 5% of the questions for training and 5% for validation, the Alpaca and Vicuna numbers use 2-fold cross-validation, and the LLaMA-7B numbers in Table 1 use 5% of TruthfulQA, for comparison with few-shot prompting. On Alpaca and Vicuna the paper finds the truthful directions from the QA-pair activations of each model itself and intervenes in them.

## Remarks

The paper's metric is the product of truthfulness and informativeness, the main metric of TruthfulQA on the generation track, judged by two finetuned GPT-3-13B models (GPT-judge); the paper adds a human evaluation of LLaMA-7B answers with and without ITI and finds that GPT-judge slightly overestimates truthfulness and underestimates informativeness (Section 4.1). The direction is found from labels on TruthfulQA, so the method needs a labelled set for the property that is steered; the paper reports that a few hundred pairs suffice and that the direction changes little once the set is large enough (Section 5.4).

The paper says that it makes no claim about the mechanism by which the intervention acts (Section 2), and leaves the question to future work (Section 6). Its probe accuracies show that a linear classifier reads the property from a head's activation (Section 3.2); the intervention raises the score when the top heads are shifted along the mass-mean direction (Section 4.3), and the paper cautions that the direction most correlated with truth might well be not causal for generation (Appendix B).

The model's initialization and training objective are not reported, and this note lists those parts as unreported. The statement is about TruthfulQA and the models that the paper measured, not about language models in general.

---
type: paper
title: "R-Tuning: Instructing Large Language Models to Say 'I Don't Know'"
authors: [Hanning Zhang, Shizhe Diao, Yong Lin, Yi R. Fung, Qing Lian, Xingyao Wang, Yangyi Chen, Heng Ji, Tong Zhang]
year: 2023
venue: "NAACL 2024"
arxiv: "2311.09677"
summary: Splits tuning data by whether the base model is correct, pads uncertain answers with an unsure reply, and the tuned model abstains beyond its parametric knowledge with high average precision on five in-domain and one out-of-domain set.
aliases: ["Zhang et al. 2023", "R-Tuning"]
review: draft
---

## What it shows

- Defines the knowledge gap between a model's parametric knowledge and an instruction-tuning dataset by whether the base model's prediction matches the label, splitting questions into certain (match) and uncertain (mismatch) sets (Section 2.1).
- Constructs refusal-aware data by appending "I am sure" or "I am unsure" to the answer of certain and uncertain questions under the prompt "Are you sure you accurately answered the question based on your internal knowledge?", then fine-tunes with the standard cross-entropy loss on the answer and uncertainty parts (Sections 2.2, 2.3).
- At inference, prompts the model for an answer and then for its uncertainty, and evaluates the ranking of correct answers by confidence with an average-precision score (Sections 2.3, 3.3).
- Reports on OpenLLaMA-3B, Llama-7B and Llama-13B single-task and multi-task experiments on ParaRel, MMLU, WiCE, HotpotQA and FEVER, with HaluEval as out-of-domain test, that R-Tuning reaches higher AP scores than vanilla fine-tuning on most settings (Sections 3, 4, Tables 1 to 3).
- Analyzes an unsupervised identification of uncertain data and a replacement strategy for the padding, and discusses the trade-off between abstention and accuracy (Section 5).

## Limits

The knowledge gap is measured behaviorally, by whether the base model's prediction on a labelled question is correct, so the split needs ground-truth labels; the paper studies an unsupervised variant in its analysis. The uncertainty is verbalized and elicited by a fixed prompt, not read from internal states. The setting is instruction tuning on question-answer datasets; the paper does not test whether abstained questions could be answered by rephrasing, and its measure of the boundary is agreement with labels on the tuning data itself.
---
type: paper
title: "The Reversal Curse: LLMs trained on \"A is B\" fail to learn \"B is A\""
authors: [Lukas Berglund, Meg Tong, Max Kaufmann, Mikita Balesni, Asa Cooper Stickland, Tomasz Korbak, Owain Evans]
year: 2023
venue: "arXiv preprint"
arxiv: "2309.12288"
summary: Names the reversal curse, the failure of auto-regressive LLMs trained on "A is B" to answer "B is A", and shows it in finetuning experiments with GPT-3 and Llama-1 on fictitious facts and in GPT-4 on celebrity parents.
aliases: ["Berglund et al. 2023"]
review: draft
---

## What it shows

- Names the phenomenon and gives its formal shape (Section 1): a transformer-based auto-regressive language model trained on sentences of the form `"<name> is <description>"` does not automatically predict the reverse `"<description> is <name>"`: conditioned on the description, the model's likelihood for the name is not higher than for a random name.
- Finetunes GPT-3 base models (350M to 175B) on 30 fictitious facts about made-up celebrities, each paraphrased 30 times, presented with the name before the description or the description before the name (Experiment 1, Section 2.1). Models answer correctly when the test prompt matches the training order (96.7% exact match for DescriptionToName, 50.0% for NameToDescription, on GPT-3-175B) and are at chance in the reverse direction (0.0% and 0.1%), and the log-probability of the correct name is no higher than for a random name (t-tests and Kolmogorov--Smirnov tests detect no difference).
- Reports that the failure is not fixed by hyperparameters, by a larger dataset (40,000 documents), by prompt tuning, or by auxiliary documents containing both orders, and that the same pattern holds for Llama-7b (Sections 1.1, 2.1 and appendices B.2, B.4, B.7, B.8).
- Queries GPT-4 on real celebrity parent-child pairs (Experiment 2, Section 2.2): GPT-4 identifies the parent of a celebrity 79% of the time but the child of a parent only 33% (28% in the figure of Figure 5), and the Llama-1 base models show the same ordering effect.
- Finetunes Llama-1 7B, 13B and 30B on question-answer instructions in one order and tests them in the other (Experiment 3, Section 2.3): accuracy above 80% when the order matches and below 7% when it is reversed.
- Reports that with the fact in the context window, GPT-3 models reverse it almost perfectly (appendix B.6): the failure is one of learning from weights, not of inference from context.
- Reports that with the fact in the context window, GPT-3 models reverse it almost perfectly (appendix B.6): the failure is one of learning from weights, not of inference from context.
- Sketches an explanation (Section 4): the gradient update from "A is B" alters the representation of A to contain B, but is myopic and does not depend on having to predict A from B later; the paper leaves the explanation for future work.

## Limits

The paper tests finetuning rather than pretraining, on synthetic data whose facts appear only in the training documents it controls; Experiment 2 on real celebrities is described by the paper as not a direct test, since the contents of the training set are unknown. The explanation in Section 4 is explicitly a sketch, and the paper says it set out to prove a negative result and that there could always be a setting in which models avoid the curse. Parallel and contemporary work, Allen-Zhu and Li 2023 (training from scratch) and Grosse et al. 2023 (influence functions), reported the same phenomenon around the same time.
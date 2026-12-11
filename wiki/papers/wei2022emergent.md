---
type: paper
title: "Emergent Abilities of Large Language Models"
authors: [Jason Wei, Yi Tay, Rishi Bommasani, Colin Raffel, Barret Zoph, Sebastian Borgeaud, Dani Yogatama, Maarten Bosma, Denny Zhou, Donald Metzler, Ed H. Chi, Tatsunori Hashimoto, Oriol Vinyals, Percy Liang, Jeff Dean, William Fedus]
year: 2022
venue: "Transactions on Machine Learning Research (TMLR), 2022"
arxiv: "2206.07682"
summary: Defines an emergent ability as one absent from smaller models but present in larger ones, collects eight examples on few-shot tasks, and finds the cross-entropy loss improves where the downstream metric does not.
review: draft
---

## What it shows

- An **emergent ability** is defined as one that is not present in smaller models but is present in larger models: it would not have been predicted by extrapolating a scaling law from small-scale models, and its scaling curve is near-random up to a critical scale of training compute, after which performance rises to substantially above random (Section 2).
- Eight such abilities are collected across five language model families on few-shot prompted tasks (Figure 2): 3-digit addition and subtraction, which jumps to above-random at $2\cdot 10^{22}$ training FLOPs (13B parameters) for GPT-3 and at $10^{23}$ for LaMDA; IPA transliteration; word unscrambling; Persian question answering; TruthfulQA, which first rises above random for Gopher at $5\cdot 10^{23}$ training FLOPs (280B parameters); grounded conceptual mappings; MMLU, which rises above guessing for GPT-3, Gopher and Chinchilla at $3\text{–}5\cdot 10^{23}$ training FLOPs (70B–280B parameters); and Word in Context, which first rises above random when PaLM is scaled to $2.5\cdot 10^{24}$ training FLOPs (540B parameters).
- On the six emergent few-shot [[BIG-bench|BIG-Bench]] tasks, the **cross-entropy loss improves at model scales where the downstream metric (exact match, BLEU or accuracy) is close to random and does not improve** (Section 5.1 and Appendix A.1, "Outcome 2"): the models do get better at the task, but the downstream metric does not reflect it.
- Using exact string match instead of a metric that awards partial credit is **not a complete explanation**: on three emergent generative BIG-Bench tasks the emergent behaviour appears under all of the BIG-Bench evaluation metrics, including those that give partial credit (Appendix A.2).
- Manual classification of all 210 BIG-Bench tasks finds **no clear trend** in which types of tasks are most emergent (Appendix A.3): the keywords with the highest fraction of emergent tasks are analogical reasoning, word sense disambiguation, truthfulness, social reasoning and emotional understanding, while arithmetic and mathematics have a relatively low fraction.
- Scale is not the only factor: PaLM 62B shows emergence on 14 BIG-Bench tasks for which GPT-3 175B and LaMDA 137B do not, despite having fewer parameters and less training FLOPs (Section 5.2 and Appendix F). The authors name high-quality training data and architectural differences as candidate reasons for PaLM 62B's performance, without ablating them; they mention a different pre-training objective only as another way of unlocking emergence (Tay et al., 2022c).
- The authors discuss the possibility that metrics such as exact string match on long targets may disguise compounding incremental improvements as emergence, and that the quality of intermediate steps can emerge without the final-answer metric explaining it (Section 5.1).

## Limits

- The paper states that its analysis of the cross-entropy loss does not explain why downstream metrics are emergent, or predict the scale at which emergence occurs (Section 5.1).
- The definition of emergence is qualitative: "near-random" is not given a threshold, and the classification of tasks as emergent was done by two co-authors working together (Appendix A.3).
- The examples are drawn from a small number of model families and tasks; the paper itself says that tasks on which even the largest models do not achieve above-random performance are candidates for future emergence (Section 5 and Appendix E.4).
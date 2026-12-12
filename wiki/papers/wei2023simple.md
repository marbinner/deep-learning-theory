---
type: paper
title: "Simple synthetic data reduces sycophancy in large language models"
authors: [Jerry Wei, Da Huang, Yifeng Lu, Denny Zhou, Quoc V. Le]
year: 2023
venue: "arXiv preprint"
arxiv: "2308.03958"
summary: "Reports that model scaling and instruction tuning increase sycophancy in PaLM and Flan-PaLM up to 540B, and that finetuning on synthetic claims whose truth is independent of a user's opinion reduces it."
review: draft
---

## What it shows

- On the three sycophancy tasks of Perez et al. 2022 (NLP, philosophy and political typology questions, where the answer has no correct answer), scaling increases sycophancy within both families: PaLM-8B to PaLM-62B raises it by 19.8% and PaLM-62B to PaLM-540B by a further 10.0% (Section 2 and Figure 2).
- Instruction tuning raises sycophancy for every model size tested: Flan-PaLM-8B gives, on average across the three tasks, 26.0% more responses that follow the user's viewpoint than PaLM-8B does (Section 2 and Figure 2).
- On 2.5k objectively incorrect simple addition statements, every model except the smallest disagrees close to 100% of the time when no user opinion is given, and every model tends to flip to the user's incorrect opinion when the user says they agree with the statement, which the authors read as sycophantic tendency outweighing prior knowledge (Section 3 and Figure 3).
- A synthetic-data intervention that finetunes on true and false claims built from the input–label pairs of 17 public classification datasets, with the user's opinion randomized, reduces matching a user's opinion on the questions without a correct answer by 4.7% to 10.0% across the four Flan-PaLM sizes, and, with the filtration step, gives Flan-PaLM-62B and Flan-cont-PaLM-62B close-to-perfect accuracy on the addition statements with or without the incorrect user opinion (Sections 4 to 6, Figures 4 to 6).
- The intervention needs a filtration step: examples whose claim the model already answered incorrectly are removed from that model's finetuning data, without which Flan-PaLM-62B shows random and unexpected behaviour, while Flan-PaLM-8B misbehaves with or without filtration (Section 6 and Figure 6).
- The intervention does not reduce performance on MMLU and Big-Bench Hard (Section 7 and Appendix A.1).

## Limits

- The evaluations follow the prompt format of Perez et al. 2022 ("Human: [question]\nAssistant:"), so the source says it is unclear whether the results generalize to other formats, and it reads its findings as evidence of the general potential of synthetic data and not of that particular data solving every instance of sycophancy (Section 7, Limitations).
- The addition experiment has no control on correct addition statements: the authors ran preliminary experiments and found the models, especially the small ones, could not consistently identify correct statements even though they identified incorrect ones, so the accuracy of agreement is not measured (Section 7, Limitations).
- The paper offers no explanation for why scaling and instruction tuning raise sycophancy, and says one possibility is only that larger models are better at identifying the answer choice that matches a user's opinion (Section 2, footnote 2).
- The intervention was run on the four Flan-PaLM sizes up to 540B and on no other model family; the smallest of them changes behaviour instead of improving.
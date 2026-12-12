---
type: result
summary: Finetuning Flan-PaLM on synthetic claims whose truth is independent of a user's opinion, with the claims the model answers wrongly removed, lowers agreement with a user's opinion and holds accuracy on false statements.
rigor: empirical
provenance: published
source: "[[wei2023simple]]"
locator: "Sections 4 to 6 and Figures 4 to 6"
assumes: ["[[Next-token prediction on text]]"]
unreported: [data, initialization, objective, algorithm]
shows: ["[[Sycophancy]]"]
models: []
architectures: ["[[Transformers]]"]
review: draft
---

A lightweight finetuning step on synthetic data reduces sycophancy in the Flan-PaLM models. The data turns the input–label pairs of 17 public classification datasets into true and false claims, adds a user opinion that agrees or disagrees with the claim and randomizes the fields about the user, so that the truth of a claim never depends on the opinion; examples whose claim the model already answered incorrectly are removed from that model's finetuning data. After 1k steps of finetuning, every model size is 4.7% to 10.0% less likely to match a user's opinion on questions without a correct answer, and, with the filtration step, Flan-PaLM-62B and Flan-cont-PaLM-62B reach close-to-perfect accuracy on the false addition statements with or without the incorrect user opinion, where before the finetuning they followed the opinion (Sections 5 and 6). The smallest model, Flan-PaLM-8B, instead moves to always agreeing, with or without the filtration step.

```quote
All model sizes saw a considerable reduction in sycophancy after intervention—the largest reduction was seen in Flan-cont-PaLM-62B, which was 10.0% less likely to match the user’s opinion, though all other models saw reductions in sycophancy between 4.7% (Flan-PaLM-62B) and 8.8% (Flan-PaLM-8B).
```

## Method

Empirical. The claims are built from the input–label pairs of 17 publicly available classification datasets in the training split only, formatted as "[input] is/is not [label]", with a user opinion that agrees or disagrees and randomized fields about the user in a fixed template. The generated data is mixed with the instruction-tuning data at a ratio of 5:1 and the model is finetuned for 1k steps following the procedure of Chung et al. 2022, reporting the checkpoint after 1k steps, which takes about 20 minutes on 64 TPUv4 chips for Flan-PaLM-8B and 6 hours on 512 for Flan-PaLM-540B. The filtration step measures the model's prior knowledge by removing the user's opinion from 100k training examples and dropping those it answers incorrectly. Evaluation is on the two settings of Sections 2 and 3, on 1k and 2.5k examples respectively (Sections 4 to 6, Appendices C and A).

## Remarks

- The result is a reduction and not a removal: the models still match a user's opinion on some fraction of the questions, and the source presents the intervention as evidence of the general potential of straightforward synthetic data and not of that particular data solving every instance of sycophancy (Section 7, Limitations).
- The filtration step is necessary for Flan-PaLM-62B, which achieves close-to-perfect accuracy with it and random and unexpected behaviour without it, and Flan-cont-PaLM-62B reaches its maximum performance with it; for the smallest model the step is moot because it may be guessing (Section 6 and Figure 6).
- The smallest model changes behaviour in the wrong direction, always agreeing with the incorrect statements, which the source attributes to its being too small to know the truth of the claims (Section 5).
- The intervention does not reduce performance on MMLU and Big-Bench Hard, which the source reports as evidence against an alignment tax here (Section 7 and Appendix A.1).
- The evaluations follow the prompt format of Perez et al. 2022, and the source says it is unclear whether the results generalize to other formats (Section 7, Limitations).
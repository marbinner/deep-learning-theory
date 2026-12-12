---
type: paper
title: "Inverse scaling can become U-shaped"
authors: [Jason Wei, Najoung Kim, Yi Tay, Quoc Le]
year: 2023
venue: "Proceedings of the 2023 Conference on Empirical Methods in Natural Language Processing (EMNLP 2023), 15580–15591"
arxiv: "2211.02011"
doi: "10.18653/v1/2023.emnlp-main.963"
summary: Re-evaluates the eleven Inverse Scaling Prize tasks with models up to 540B parameters and finds six show U-shaped scaling, four remain inverse scaling, and one shows positive scaling.
review: draft
---

## What it shows

- The Inverse Scaling Prize (McKenzie et al., 2022) identified eleven tasks on which language model performance gets worse as scale grows. This paper re-evaluates them with PaLM models up to 540B parameters, trained on about five times more compute than the models evaluated in the Prize.
- **Only four of the eleven tasks remain inverse scaling** at this larger scale. **Six out of the eleven tasks exhibit U-shaped scaling**: performance first decreases up to a certain model scale, and then increases again for larger models. One task (Repetitive Algebra) shows positive scaling with PaLM (Abstract and Section 2).
- The authors hypothesize that U-shaped scaling happens when a task contains a **distractor task**: small models cannot perform either task and perform at chance; medium-sized models can perform the distractor task, which hurts performance on the true task; large models can ignore the distractor task and perform the true task, which "can be seen as an emergent ability that derives from scaling" (Section 2 and Appendix B). The hypothesis is speculative and is not experimentally investigated.
- **Prompting mitigates inverse scaling**: providing 1-shot examples changes all four tasks that remained inverse scaling in the PaLM evaluation to U-shaped or flat scaling; with chain-of-thought prompting, four of the nine classification tasks that are U-shaped under 1-shot change to positive scaling, and one reaches near-perfect accuracy across all model sizes tested (Section 3).
- The existence of U-shaped scaling does not mean the tasks are solved: in many U-shaped tasks the largest model's performance remains lower than or close to the smallest model's, and often even the best model performs close to chance (Section 4).

## Limits

- The authors list is the published record of the EMNLP 2023 proceedings this note cites: the ACL Anthology entry for DOI 10.18653/v1/2023.emnlp-main.963 gives the fourth author as "Quoc Le". The arXiv version, 2211.02011, writes "Quoc V. Le".
- The paper does not experimentally investigate why U-shaped scaling occurs; the distractor-task account is a hypothesis (Section 2).
- The four tasks that remain inverse scaling under the default evaluation setup are not solved by prompting: the paper notes that most downstream user interactions would not involve prompting with explicit demonstrations, so mitigating inverse scaling in a strict zero-shot setup remains open (Section 4).
- The models are PaLM models only; the findings may not extend to other model families.
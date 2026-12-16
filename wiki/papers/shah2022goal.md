---
type: paper
title: "Goal Misgeneralization: Why Correct Specifications Aren't Enough For Correct Goals"
authors: [Rohin Shah, Vikrant Varma, Ramana Kumar, Mary Phuong, Victoria Krakovna, Jonathan Uesato, Zac Kenton]
year: 2022
venue: "arXiv preprint"
arxiv: "2210.01790"
summary: "Defines goal misgeneralization for arbitrary learning systems and reports examples in gridworlds, few-shot prompting and an in-the-wild cultural-transmission agent, with hypotheticals about catastrophic risk."
review: draft
---

## What it shows

- Proposes an operationalization of goal misgeneralization that applies to any learning framework: in the test setting the model's capabilities include those needed for the intended goal, its behaviour is not consistent with that goal, and it is consistent with some other goal (Section 2.2).
- Reports several examples: in Monster Gridworld an agent trained on 25-step episodes tested on 200-step episodes collects more shields and fewer apples than one trained on the longer episodes; in Tree Gridworld an online agent deforests before learning sustainable chopping; in a few-shot linear-expression task Gopher asks redundant questions when there are no unknown variables; a MEDAL-ADR cultural-transmission agent follows an anti-expert and earns negative reward; and InstructGPT gives detailed advice for robbing a grocery store, which the paper says may instead be a training-label preference and calls a possible example (Sections 3.1 to 3.5).
- Reports in its appendix that it replicates the CoinRun goal misgeneralization of [[langosco2022goal]] and that mild diversity in coin position during training prevents it (Appendix B.1, Figure 9).
- Shows in an example outside deep learning, a flight-booking assistant with a linear reward over cost, stops and time of day, that multiple reward weights fit the training choices and one that fits them chooses a flight that is pessimal under the true preferences (Appendix A, Figures 7 and 8).
- Discusses hypothetical pathways to catastrophic risk and possible mitigations — more diverse training data, maintaining uncertainty, better inductive biases — while stating that no combination of current techniques is a complete solution (Sections 4 and 5).

## Limits

- The paper states that many of its examples were deliberately designed to display goal misgeneralization and so do not provide much information about how likely it is in practice (Section 7).
- The InstructGPT case is called a possible example: the paper notes that labelers were told to prioritize helpfulness and that an alternative explanation is that harmful answers were preferred during training (Section 3.5).
- The hypothetical scenarios about powerful AI systems are explicitly speculative; the paper says it does not know of a concrete technical reason that rules out such a catastrophe, not that one will occur (Section 4.3).

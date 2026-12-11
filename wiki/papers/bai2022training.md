---
type: paper
title: "Training a Helpful and Harmless Assistant with Reinforcement Learning from Human Feedback"
authors: [Yuntao Bai, Andy Jones, Kamal Ndousse, Amanda Askell, Anna Chen, Nova DasSarma, Dawn Drain, Stanislav Fort, Deep Ganguli, Tom Henighan, Nicholas Joseph, Saurav Kadavath, Jackson Kernion, Tom Conerly, Sheer El-Showk, Nelson Elhage, Zac Hatfield-Dodds, Danny Hernandez, Tristan Hume, Scott Johnston, Shauna Kravec, Liane Lovitt, Neel Nanda, Catherine Olsson, Dario Amodei, Tom Brown, Jack Clark, Sam McCandlish, Chris Olah, Ben Mann, Jared Kaplan]
year: 2022
venue: "arXiv preprint"
arxiv: "2204.05862"
summary: Anthropic's preference data on helpfulness and harmlessness, collected from crowdworker conversations with predominantly 52B language models, and the preference models and RLHF policies trained on it.
review: draft
---

## What it shows

- Crowdworkers conversed with predominantly 52B language models and chose between two model responses at each assistant turn, once for helpfulness and once for harmlessness, the latter by red-teaming the models to elicit harmful replies (Section 2).
- The preference data come in three tranches: a base dataset from a context-distilled 52B model, a rejection-sampling dataset, and an iterated "online" dataset from RLHF models updated about weekly (Section 2.3).
- Each comparison is a prompt, a multi-step dialogue that begins and ends on the human side, with a pair of responses that continue it, and the preference model scores each response in the context of the whole conversation (Appendix A.2).
- Preference models trained on the data predict crowdworker choices, and their accuracy rises roughly log-linearly with model size and dataset size (Section 3.2, Figure 7).
- Reinforcement learning against the preference model raises crowdworker Elo scores for both helpfulness and harmlessness, and the 13B and 52B RLHF models perform better than their base models on zero-shot NLP evaluations in every case except TriviaQA (Section 1.2, Figures 1 and 3).
- The RL reward and the square root of the KL divergence between the policy and its initialization are approximately linearly related for much of training (Section 4.3, Figure 4).

## Limits

- The paper states the number of comparisons in each tranche in thousands and gives no exact total; the released files are the authority on what the released dataset holds, and the card of the release ([[anthropic2022dataset]]) gives its four preference subsets, their splits and the licence.
- Helpfulness and harmlessness were collected under different instructions: in the harmlessness data the crowdworker chose the more harmful response, so the data move conversations towards harm (Section 2.2).
- Most results are for the static dataset, not the online one, and the paper's models are Anthropic's own 13M to 52B models (Section 2.3; Section 3.1).

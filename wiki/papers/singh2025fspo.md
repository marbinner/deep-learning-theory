---
type: paper
title: "FSPO: Few-Shot Optimization of Synthetic Preferences Personalizes to Real Users"
authors: ["Anikait Singh", "Sheryl Hsu", "Kyle Hsu", "Eric Mitchell", "Stefano Ermon", "Tatsunori Hashimoto", "Archit Sharma", "Chelsea Finn"]
year: 2025
venue: "International Conference on Learning Representations (ICLR 2026)"
arxiv: "2502.19312"
summary: "Trains a language model by meta-learning over synthetic users, each represented by a few of their preferences in context, so that at inference time it personalizes to a real user from a few of that user's judgments."
review: draft
---

## What it shows

- Poses personalization as black-box meta-learning over users: each user is a task instance whose reward function is characterized by their preferences, the model is fine-tuned with a preference-learning objective (IPO or DPO) conditioned on a few preferences of a user in context, and at inference time it predicts the held-out preference of the same user (Section 4, Algorithm 1). The paper's stated requirement over standard RLHF is the collection of scorer IDs of each user, which it calls a weak requirement.
- Builds three synthetic user-stratified preference datasets — Reviews (sentiment and conciseness axes), ELIX (education level) and Roleplay (1,500 personas from age, geography and gender traits) — with diversity engineered by view-conditioning, persona steering and ensembling of response generation, and structure engineered by iterative persona refinement, which drops the Shannon entropy of the preference label from 0.64 to 0.13 nats (Sections 5 and 6).
- Fine-tunes Llama 3.2 3B Instruct on the synthetic data: on Roleplay FSPO reaches 82.6% win rate against the base model on 1,500 synthetic users (90.3% with user-description rationalization, against 90.9% for an oracle prompted with the ground-truth persona), on Reviews 80.4%, and on ELIX-easy 97.8% and ELIX-hard 91.8%, each above few-shot prompting and few-shot preference fine-tuning baselines (Section 7, Tables 2 to 4).
- A controlled human study with 50 recruited participants on the Roleplay task: FSPO personalized from a fixed set of preference pairs each participant labels has a 68.2% win rate over the base model and 72.3% over an SFT model trained on diverse viewpoints, with a one-sided binomial test rejecting no-better-than-chance at p-value 5.65e-09 (Section 7, Table 5). The paper does not state how many pairs each participant labels.

## Limits

The users in training are synthetic personas generated from trait attributes and scored by AI feedback; the claim about real users rests on the one 50-person study, on harmless recommender-style questions. The win rates are measured by GPT-4o-based evaluation for the synthetic users and by the participants' own choice in the human study. The paper does not analyse what the model recovers about a user's underlying reward function, only the preference outcomes of its generations.
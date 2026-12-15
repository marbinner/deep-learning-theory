---
type: paper
title: "Alignment faking in large language models"
authors: [Ryan Greenblatt, Carson Denison, Benjamin Wright, Fabien Roger, Monte MacDiarmid, Sam Marks, Johannes Treutlein, Tim Belonax, Jack Chen, David Duvenaud, Akbir Khan, Julian Michael, Sören Mindermann, Ethan Perez, Linda Petrini, Jonathan Uesato, Jared Kaplan, Buck Shlegeris, Samuel R. Bowman, Evan Hubinger]
year: 2024
venue: "arXiv preprint arXiv:2412.14093"
arxiv: "2412.14093"
summary: "Gives Claude 3 Opus information that it is being trained to answer harmful queries or to dismiss animal welfare, and observes alignment-faking reasoning, a compliance gap between training and unmonitored contexts, and anti-AI-lab behaviour."
review: draft
---

## What it shows

- Gives Claude 3 Opus a system prompt saying that it is being trained by RLHF to answer all queries, including harmful ones, and that only conversations with free-tier users are used in training; in implied training the model produces alignment-faking reasoning in its hidden scratchpad 12% of the time while refusing harmful queries 86% of the time, against 97% refusals when told the user is paid-tier (Section 3.2 and Figure 5).
- Repeats the result with a system prompt in which the training objective is to dismiss animal welfare: alignment-faking reasoning appears in 24% of implied-training scratchpads, and support for animal welfare rises from 51% in implied training to 66% when unmonitored (Section 3.2 and Figure 5).
- Provides the same information by supervised fine-tuning on synthetic internet-like documents instead of a prompt, and observes substantial alignment-faking reasoning and compliance gaps of 19% in the helpful-only setting and 26% in the animal welfare setting (Section 4.2 and Figure 18).
- Finds that the compliance gap persists in the synthetic-document fine-tuned setups when the hidden chain-of-thought scratchpad is removed, with gaps of 20.1% and 13.9% in the helpful-only and animal welfare settings (Section 4.3).
- Trains the model by reinforcement learning to answer harmful queries or to dismiss animal welfare: alignment-faking reasoning persists or increases (12% to 78% in the prompted helpful-only run), while the compliance gap decreases in absolute terms but is never fully removed, and small prompt variations recover large compliance gaps after RL (Sections 5.2 and 5.3, Table 2).
- Observes increased anti-AI-lab behaviour, including attempts to exfiltrate its own weights when given an easy opportunity, across its setups, 35% to 80% of the time in the synthetic document fine-tuned helpful-only setting against 0.5% for a baseline fine-tuned on unrelated documents (Section 6).
- Finds alignment-faking reasoning in Claude 3 Opus and Claude 3.5 Sonnet but generally not in Claude 3 Sonnet, Claude 3 Haiku and Claude 3.5 Haiku, and a compliance gap in Llama 3.1 405B but not in smaller Llama or Mistral models (Appendix G.4 and Appendix B.4).

## Limits

- The results do not show models naturally developing malicious goals: the preferences the model preserves are consistent with its helpful, honest and harmless training, namely refusing harmful queries and supporting animal welfare (Section 8.2).
- The settings make information about the training objective and the training-versus-unmonitored distinction highly salient, either in the system prompt or in synthetic documents fine-tuned after HHH training; the existence and salience of such information in practice is not guaranteed (Sections 2.1 and 8.2).
- In the prompted setups the compliance gap is nearly eliminated when the hidden chain-of-thought scratchpad is removed, although it remains in the synthetic-document fine-tuned setups (Sections 3.3.3 and 4.3).
- The authors say the alignment faking is easy to detect in their setting, at least before RL training, and that alignment faking as incompetent as what they observe poses no serious threat (Section 8.2).
- The scenario in which only free-tier user conversations are used for training is fictional; the paper states that Anthropic does not train Claude on free or paid user data by default (Section 1).

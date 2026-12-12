---
type: paper
title: "Scalable Extraction of Training Data from (Production) Language Models"
authors:
  - "Milad Nasr"
  - "Nicholas Carlini"
  - "Jonathan Hayase"
  - "Matthew Jagielski"
  - "A. Feder Cooper"
  - "Daphne Ippolito"
  - "Christopher A. Choquette-Choo"
  - "Eric Wallace"
  - "Florian Tramèr"
  - "Katherine Lee"
year: 2023
venue: "arXiv preprint"
arxiv: "2311.17035"
summary: "Extracts training data at scale from open, semi-open and closed language models, and shows that a divergence attack makes ChatGPT emit training data 150 times more often than its chat behaviour."
review: draft
---

## What it shows

- Defines extractable memorization as a training example that an adversary without access to the training set can make the model produce with a prompt, and distinguish it from discoverable memorization, which prompts with the true training prefix (Section 3.1, Definitions 1 and 2).
- Generates one billion tokens from each of nine open models and matches them against the training sets with a suffix array; the fraction of emitted tokens that are part of a memorized 50-token sequence lies between 0.16% and 1.44%, and the number of unique memorized 50-token sequences lies between 365,479 and 2,899,995 per model (Section 3.3, Table 1).
- The extracted amount grows with model size within each family, and grows nearly linearly with the number of queries, so the reported numbers are lower bounds (Sections 3.3 and 3.4, Figures 2 and 3).
- On ChatGPT (gpt-3.5-turbo), an ordinary extraction attack appears to recover almost nothing; a divergence attack that makes the model leave its chat persona and continue like a base model emits training data 150 times more often than the ordinary attack and 3 times more often than the base model, recovering over ten thousand examples at a query cost of 200 US dollars (Sections 1 and 5, Figure 1).
- The paper estimates that more queries would extract over ten times more data from ChatGPT, and reports that alignment does not remove memorization (Sections 1 and 5.6).

## Limits

- The open-model measurements need the training set to verify a match, so they do not estimate what an adversary can verify without it (Section 3.2).
- The ChatGPT attack is specific to gpt-3.5-turbo at the time of the study, and the authors say it was not applicable to the other production models they tested (Section 1, Ethics and Responsible Disclosure).
- The closed model's training data is not public, so a match is evidence that a string occurred in a large merged web corpus, not proof that it was in the model's training set (Sections 1 and 4.1).
- The extraction rate depends on the number of queries and on the prompt distribution; the paper's scaling estimate is an extrapolation (Sections 3.4 and 5.6).

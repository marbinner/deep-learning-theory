---
type: paper
title: "Large Language Monkeys: Scaling Inference Compute with Repeated Sampling"
authors: [Bradley Brown, Jordan Juravsky, Ryan Ehrlich, Ronald Clark, Quoc V. Le, Christopher Ré, Azalia Mirhoseini]
year: 2024
venue: arXiv preprint
arxiv: "2407.21787"
summary: "Measures how the fraction of problems solved by at least one of many independently drawn samples grows with the number of samples, and finds that selection methods fail to keep up."
review: draft
---

## What it shows

- Across five pass-fail tasks coverage grows with the number of samples, which are drawn independently at positive temperature (Section 2, Section 5, Appendix A); on MATH and CodeContests the models span 70 million to 70 billion parameters (Section 2.2).
- The coverage curve is often close to log-linear over four orders of magnitude, from 1 to 10,000 samples, and is fitted by an exponentiated power law, in which the coverage is the exponential of a constant times a power of the number of samples (Section 3.1, Equation 3).
- Where answers can be checked automatically, higher coverage becomes a higher solve rate: on SWE-bench Lite, 250 samples from [[DeepSeek-Coder-V2|DeepSeek-Coder-V2-Instruct]] solve 56% of issues against 15.9% for one sample (Section 2.1).
- Where they cannot, majority voting and reward-model selection plateau around 100 samples while coverage keeps rising: on MATH with Llama-3-8B-Instruct, coverage rises from 82.9% to 98.44% between 100 and 10,000 samples while selection rises from 40.50% to 41.41% (Introduction, Section 4.1).

## Limits

- The paper measures coverage with an oracle verifier; it says the gains reach a real system only where a verifier can identify the correct sample, and that no method it tried does so beyond about a hundred samples on MATH and GSM8K (Section 4).
- The fitted power law is an empirical fit, not a law of the model: the paper says it is not as exact as training scaling laws, with MiniF2F-MATH as the clearest exception (Section 3.1).
- Coverage is computed from 10,000 samples per problem on 128-problem subsets for GSM8K and MATH, and the Pythia models reach zero coverage on CodeContests (Section 2.2).

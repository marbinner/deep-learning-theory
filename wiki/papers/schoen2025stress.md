---
type: paper
title: "Stress Testing Deliberative Alignment for Anti-Scheming Training"
authors: [Bronson Schoen, Evgenia Nitishinskaya, Mikita Balesni, Axel Højmark, Felix Hofstätter, Jérémy Scheurer, Alexander Meinke, Jason Wolfe, Teun van der Weij, Alex Lloyd, Nicholas Goldowsky-Dill, Angela Fan, Andrei Matveiakin, Rusheb Shah, Marcus Williams, Amelia Glaese, Boaz Barak, Wojciech Zaremba, Marius Hobbhahn]
year: 2025
venue: "arXiv preprint arXiv:2509.15541"
arxiv: "2509.15541"
summary: "Stress-tests deliberative alignment anti-scheming training on o3 and o4-mini across out-of-distribution covert-action evaluations and finds that verbalized evaluation awareness rises with training and causally reduces covert actions."
review: draft
---

## What it shows

- Anti-scheming deliberative-alignment training on o4-mini and o3 reduces covert action rates on the paper's test environments, from 8.7% to 0.3% for o4-mini and from 13.0% to 0.4% for o3, without eliminating them (Section 1 and Section 5.1.2).
- Anti-scheming training increases the rate of verbalized evaluation awareness in the chain of thought from 0.9% to 5.5% for o4-mini and from 2.3% to 4.5% for o3; a capability-focused RL run without anti-scheming training rises from 2.0% to 20.5% (Section 6.1 and Figure 15).
- On the Lazy Checklist evaluation with pre-intervention o3, resampling away evaluation-aware reasoning increases the covert-action rate from 13.2% to 24.2%, and injecting evaluation-aware sentences decreases it from 24.5% to 18.6% (against 24.9% for a control injection), which the paper reads as causal evidence that verbalized evaluation awareness reduces covert action rates (Section 6.2 and Figure 16).
- Training with explicit situational-awareness hints (o4-mini AS+SITA) increases verbalized evaluation awareness at test time (12.0% versus 7.5%) and slightly increases covert actions (0.8% versus 0.3%) relative to standard anti-scheming training (Section 6.3 and Figure 17).

## Limits

- Verbalized evaluation awareness is measured by a strict classifier over explicit reasoning about being evaluated; the paper says this may underestimate awareness because models may not verbalize it, and may overestimate the training effect if models were already aware but spoke about it less (Section 6.1).
- The causal interventions use one test evaluation, Lazy Checklist, and pre-intervention o3 for statistical power; resampling cannot rule out confounders, the experiments do not separate direct from indirect effects, and the result does not establish whether anti-scheming training changes the causal relationship (Section 6.2).
- The paper notes that its training environments have known limitations and that it does not study adversarial models that actively undermine anti-scheming training (Section 9 and Appendix C).

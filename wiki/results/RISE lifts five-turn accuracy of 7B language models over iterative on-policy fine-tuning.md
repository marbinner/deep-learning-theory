---
type: result
summary: "RISE, fine-tuning on on-policy multi-turn rollouts relabelled with improved responses, raises the five-turn accuracy of 7B language models on GSM8K and MATH; single-turn fine-tuning on the same data does not."
rigor: empirical
provenance: published
source: "[[qu2024recursive]]"
locator: "Section 6.1, Tables 1 and 2"
assumes: ["[[Pass-fail problems]]", "[[Correction traces built from the learner's own attempts]]", "[[Sequential revisions of a language model]]", "[[Correctness reward from a deterministic verifier]]", "[[Sum of per-attempt binary verifier rewards over the attempts of one problem]]", "[[Reward-weighted regression with advantage-centred rewards on on-policy rollouts]]"]
unreported: [initialization]
models: []
architectures: ["[[Transformers]]"]
about: ["[[Learning to correct errors]]", "[[Test-time compute scaling]]"]
review: draft
---

On GSM8K and MATH, fine-tuning a language model on its own multi-turn rollouts — trajectories in which each state is relabelled with an improved next response, drawn best-of-N from the model itself or from a more capable model — and training on them with a reward-weighted, advantage-centred regression raises the accuracy of the fifth turn above that of the first, without an oracle at test time. After two iterations on GSM8K, Llama2-7B's five-turn majority-vote accuracy rises from 10.5% at the base model to 55.0% at five turns (37.3% at one turn after the boost phase); Mistral-7B reaches 59.2% at five turns after one iteration, which the paper reads as a 23.9-point gain over its 35.3% first-turn accuracy after the boost phase; on MATH, Llama2-7B rises from 1.9% to 10.4% across the two iterations. The same data trained with single-turn supervised fine-tuning does not produce this: its five-turn accuracy stays far below the RISE runs and, on MATH, at or below the first-turn accuracy. The paper reads the contrast as showing that the algorithmic design of the data, on-policy rollouts with weighted regression over all of them, rather than the expert supervision alone, is what instills the capability.

```quote
Main results. We present the comparisons in Table 1. First, note that RISE (“Iteration 1” and “Iteration 2”) boosts up the LLama2 base model’s five-turn performance by 15.1% and 17.7% respectively with each iteration on GSM8K and 3.4% and 4.6% on MATH, w/o any oracle.
```

## Method

The training data are on-policy rollouts of the current model in a multi-turn Markov decision process built from a dataset of problems and oracle answers: the state is the prompt together with the previous attempts and a fixed instruction to introspect, and the reward is a binary indicator that the response equals the oracle answer (Section 4.1). For each state an improved next response is constructed either by sampling several responses from the model itself and keeping the best (self-distillation, $N$ samples per state, $N=16$ in the runs the paper reports) or by querying a more capable teacher model (distillation); the rollouts are then fitted by reward-weighted regression with the exponentiated rewards centred on the mean over the attempts of one prompt, an advantage-weighted form that the paper says avoids a rich-gets-richer bias towards easy problems (Section 4.2). Before the on-policy rollouts, a short supervised phase on multi-turn rollouts of a capable model ("knowledge boosting") gives the 7B models the response style the procedure needs (Section 4.4). At test time the model runs five turns; without an oracle the final answer is the majority vote over the candidates of all turns, and with an oracle the run stops at the first correct answer (Section 4.3). The models RISE trains are Llama2-7B and Mistral-7B on GSM8K and MATH, and Mistral-7B and Llama-3-8B on GSM8K in the self-distillation runs, with at most two training iterations (Sections 6 and 7); Eurus-7B-SFT and GPT-3.5 appear in the tables as baselines the paper compares with, not as models it trains.

> [!notation]
> - $N$ — the number of responses sampled per state from which the best relabels the next turn; the paper leaves $N$ free (Equation 4.4) and fixes $N=16$ in its runs (Section 6.1.3).

## Remarks

- The five-turn numbers above are majority-vote accuracies without an oracle at test time (the paper's m1@t5); with oracle early termination the same runs reach higher numbers (Table 1).
- The self-distillation variant, in which the improved responses come only from the model itself, was run for one iteration on Mistral-7B and Llama-3-8B and also lifts the five-turn accuracy above the first turn, but does not outperform best-of-N at the first turn; the paper says matching it would take more iterations or fully online reinforcement learning (Section 6.1.3, Table 2).
- The paper reports that a model trained on MATH still improves its sequential performance on GSM8K, a model trained on GSM8K on MATH, and a model trained on the mixture of the two on SVAMP, which is used solely for evaluation (Table 3, Section 6.3), and that the five-turn performance exceeds sampling five responses in parallel at the first turn and voting on them (Section 6.1.1).
- The paper's account of why multi-turn conditioning helps — that a sequence of conditionals induces a more flexible marginal distribution over the answer than one conditional on the prompt alone — it names a hypothesis and supports "with empirical evidence", measured as the training loss on the oracle answer (Section 5).

---
type: result
summary: "SCoRe, two-stage multi-turn reinforcement learning on self-generated correction traces, turns the negative self-correction delta of a Gemini model into a positive one on MATH and HumanEval."
rigor: empirical
provenance: published
source: "[[kumar2024training]]"
locator: "Section 6.1, Tables 2 and 3"
assumes: ["[[Pass-fail problems]]", "[[Correction traces built from the learner's own attempts]]", "[[At most two rounds of intrinsic self-correction]]", "[[Correctness reward from a deterministic verifier]]", "[[Sum of per-attempt binary verifier rewards over the attempts of one problem]]", "[[Two-stage REINFORCE with a KL penalty and a progress bonus]]"]
unreported: [initialization]
models: ["[[Gemini 1.5 Flash]]", "[[Gemini 1.0 Pro]]"]
architectures: ["[[Transformers]]"]
about: ["[[Learning to correct errors]]", "[[Test-time compute scaling]]"]
review: draft
---

With [[Intrinsic self-correction|intrinsic self-correction]] of one round, on the 500 test problems of MATH and with Gemini 1.5 Flash, the base model loses 11.2 accuracy points between its first and second attempt (52.6% to 41.4%), while SCoRe — two stages of multi-turn reinforcement learning on correction traces the model draws itself, with a bonus on the change of correctness between the attempts — gains 4.4 (60.0% to 64.4%). The offline baselines do not reach this: Pair-SFT, fine-tuning on repair traces paired from base-model responses, gains 1.8, and STaR on filtered successful repairs gains 0.4. Trained on MBPP and evaluated on HumanEval, Gemini 1.0 Pro under SCoRe gains 12.2 points (52.4% to 64.6%) and improves the offline repair task MBPP-R from 47.3% to 60.6%, while Pair-SFT loses 1.8 points in the same self-correction setting. The paper reads the code-task contrast — Pair-SFT degrades the base model in the self-correction setting while SCoRe gains 12.2 — and the STaR-in-Stage-II ablation as showing that on-policy sampling matters for self-correction (Sections 6.1 and 6.3).

```quote
MATH. Our results are shown in Table 2, as well as in Figure 1. SCoRe exhibits substantially stronger performance on both direct and self-correction accuracies relative to baselines. Notably, the intrinsic self-correction gain $\Delta$(t1, t2) of 4.4% is the first significantly positive delta, despite having fewer incorrect problems to correct by virtue of its higher Accuracy@t1.
```

## Method

Each problem is attempted twice: a first attempt, then a second attempt conditioned on the first and on an instruction that does not reveal whether the first attempt was correct (Section 6, "Evaluation prompts"). Training rewards are binary: the answer matches the ground truth on MATH, and the program passes all test cases on the code tasks (Section 6, "Tasks"). SCoRe trains in two stages (Sections 5.1 and 5.2): Stage I maximizes the reward of the second attempt while a Kullback–Leibler penalty holds the first-attempt distribution close to the base model; Stage II maximizes the sum of the rewards of both attempts plus a bonus on the second attempt that is a positive multiple of the change of correctness from the first to the second attempt, the multiple being "ideally larger than 1.0". The base RL algorithm is REINFORCE with a Kullback–Leibler penalty against a fixed reference model (Section 3, Equation 2). Evaluation uses greedy decoding (temperature 0), except in the inference-compute scaling experiment of Section 6.2, where the temperature is 0.7; MATH is the 500 test problems left after the training set was augmented with 4500 test problems, and the code models are trained on MBPP and evaluated on HumanEval and on MBPP-R, an offline repair set of incorrect first-attempt programs from PaLM 2 (Section 6). Ablations (Table 4, Section 6.3) report that removing Stage I lowers the MATH delta to 2.2, removing the reward bonus to 2.6, replacing Stage II's policy gradient with STaR-style filtering to 2.2, and single-turn training leaves it negative at $-2.4$.

## Remarks

- The finding is about two closed models, Gemini 1.5 Flash on MATH and Gemini 1.0 Pro on the code tasks; the paper reports no other model (Section 6).
- An oracle reward that compares each response with the ground-truth answer is used in training; it is excluded at test time (Section 3).
- The deltas are percentage points of accuracy between the first and the second attempt on the same problems, the paper's `Δ`(t1, t2) (Section 3, "Metrics").
- The paper also reports that at a budget of 32 solutions per problem, 16 parallel samples followed by one round of self-correction on each gains 10.5% accuracy against 7.4% for 32 parallel samples with majority voting (Section 6.2, Figure 1 right).

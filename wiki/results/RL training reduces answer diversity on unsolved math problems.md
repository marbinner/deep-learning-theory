---
type: result
summary: "On math reasoning with GRPO, RL training eventually solves fewer questions than the base model at equal samples and reduces answer diversity on unsolved questions."
rigor: empirical
provenance: published
source: "[[song2025outcome]]"
locator: "Section 2.2, Figure 2"
assumes: ["[[Reinforcement learning with verifiable rewards]]", "[[Correctness reward from a deterministic verifier]]", "[[Math RL training on MATH and a DAPO subset]]", "[[Group relative policy optimization]]", "[[Pass-fail problems]]", "[[Repeated sampling from a language model]]", "[[Initialization from a pretrained language model]]"]
architectures: ["[[Transformers]]"]
about: ["[[Diversity under reward optimization]]"]
review: draft
---

On mathematical reasoning with on-policy [[Group relative policy optimization|GRPO]] and a correctness verifier, [[Reinforcement learning with verifiable rewards|RL]] training on the Llama-3.1-8B-Instruct and Qwen-2.5-7B-Base models (on the wiki, [[Llama 3.1 8B]] and [[Qwen2.5-7B]]) eventually solves fewer training questions than the base model given the same number of samples, and the cumulative number of distinct answers sampled is lower than the base model's on average and even lower on the unsolved questions, a phenomenon the source calls the transfer of diversity degradation.

```quote
RL eventually solves fewer questions than the base model. At the beginning of the RL training, the rate of questions solving is faster than the base model, which is expected, as RL quickly converges to the correct answers on the ones that it can easily solve. However, as training continues, the rate of question solving decreases faster than the base model, and eventually RL solves fewer questions than the base model with the same amount of samples on the training set.
[...]
Transfer of diversity degradation across questions.
In an ideal setting where the training dynamics are independent across questions, vanilla RL training should never underperform the base model. This is because the model does not update on questions $x$ it has not solved yet (i.e., it receives zero gradient on those questions), so its behavior on those questions is equivalent to the base model, i.e., $\mathcal{A}^{\pi_{\textsf{RL}}}(x)=\mathcal{A}^{\pi_{\mathsf{base}}}(x)$. The observed diversity degradation can therefore be explained as follows: once the model concentrates its answers on questions it has solved, this reduced diversity propagates to unsolved questions as well.
```

## Method

The source trains Llama-3.1-8B-Instruct and Qwen-2.5-7B-Base with on-policy GRPO on the MATH training set (7,500 questions) and on a 3,840-question subset of the DAPO training set, with a verifier reward equal to one for an answer equivalent to the ground truth under `math_verify` (Section 2.1). During RL training each epoch draws 16 trajectories per question, and the source compares the $k=nt$ samples seen by epoch $t$ with $k$ samples from the base model on the same questions, measuring the total number of questions solved and the total number of distinct answers (Section 2.2, Figure 2). The comparison uses $n=16$ for pass@$k$ and $n=8$ for diff@$k$.

## Remarks

- The source measures diversity through distinct final answers checked by `math_verify`, not through distinct reasoning traces (Section 2.1).
- On the same measurements, the source reports that the base model's answer support has fewer than 50 answers per question on average at a large sample budget, and that batch exploration improves test-time diversity while historical UCB-style exploration improves accuracy (Sections 2.2–4).
- The transfer result compares unsolved questions within the training set during the same run; it does not test learning a suppressed reasoning strategy on a separate later task.

---
type: result
summary: "On MATH and GSM8K, majority voting and reward-model selection stop improving after about a hundred samples while coverage keeps rising past 95%."
rigor: empirical
provenance: published
source: "[[brown2024large]]"
locator: "Sections 4.1 and 1, Figure 7"
assumes: ["[[Pass-fail problems]]", "[[Repeated sampling from a language model]]", "[[Majority voting]]"]
unreported: [initialization, objective]
architectures: ["[[Transformers]]"]
uses: ["[[Best-of-N sampling]]"]
quantity: ["[[Coverage of repeated sampling]]"]
about: ["[[Test-time compute scaling]]"]
review: draft
---

On the 128-problem subsets of MATH and GSM8K, with 10,000 samples per problem from Llama-3-8B-Instruct and Llama-3-70B-Instruct, three rules for choosing an answer from the samples — [[majority voting]], best-of-$N$ by a reward model, and majority voting weighted by a reward model — all stop improving at about 100 samples, while [[coverage of repeated sampling]] goes on rising and passes 95%. On MATH with Llama-3-8B-Instruct the coverage rises from 82.9% at 100 samples to 98.44% at 10,000, and the best of the three selection rules rises only from 40.50% to 41.41% over the same range. The gap between coverage and the success rate of these rules measures how far precision falls short, and it grows with the number of samples (Section 4.1).

```quote
While success rates initially increase with the number of samples for all three methods, they plateau around 100 samples. Meanwhile, coverage continues to increase with the number of samples and eventually exceeds 95%. In the case of majority voting, this success rate saturation is intuitive, since the occurrence of rare, correct solutions does not affect the most common answer that majority voting chooses.
```

## Method

The 10,000-sample collections of Section 2 are reused. For each $k$ the three rules are applied to 100 random subsets of size $k$, and the mean and one standard deviation across the subsets are reported. Majority voting takes the plurality answer, where two answers are equal if they are exact string matches or equivalent under the dataset's answer comparison; reward-model best-of-$N$ takes the answer of the highest-scoring sample, with ArmoRM-Llama3-8B-v0.1 as the reward model; reward-model-weighted voting sums the reward-model score over the samples that share a final answer and takes the largest sum (Section 4.1, Appendix D).

## Remarks

- The paper reports the saturation for both model sizes and both datasets, and its figure shows none of the three rules reaching the coverage as the samples grow (Section 4.1, Figure 7).
- The finding is about the rules that were tried, not about all possible verifiers: proof checkers and unit tests check samples automatically on the tasks that have them, so coverage is close to the success rate, and the paper reports that these checks also give false positives and false negatives (Sections 2 and 4.2).
- The paper also reports that over 90% of the chains of thought it graded from correct samples are faithful, so the signal for a verifier is present even where the reward model fails to use it (Section 4.1, Table 2).
- Majority voting cannot use a rare correct answer at all when another answer is more common, which is the explanation the paper gives for its saturation (Section 4.1).

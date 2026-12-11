---
type: result
summary: "Across five pass-fail task sets, coverage rises with the number of samples over four orders of magnitude; on MATH and CodeContests the models run from 70 million to 70 billion parameters, and the logarithm of coverage is often a power law."
rigor: empirical
provenance: published
source: "[[brown2024large]]"
locator: "Sections 2.1, 2.2 and 3.1, Equation 3"
assumes: ["[[Pass-fail problems]]", "[[Repeated sampling from a language model]]"]
unreported: [initialization, objective]
architectures: ["[[Transformers]]"]
quantity: ["[[Coverage of repeated sampling]]"]
about: ["[[Test-time compute scaling]]"]
review: draft
---

On GSM8K, MATH, MiniF2F-MATH, CodeContests and SWE-bench Lite — five [[pass-fail problems|pass-fail problem sets]] — [[coverage of repeated sampling]] rises with the number of samples $k$, drawn by [[repeated sampling from a language model]]: up to 10,000 samples per problem on the first four and up to 250 on SWE-bench Lite. With Gemma-2B on CodeContests it rises from a pass@1 of 0.02% to 7.1% at $k = 10{,}000$, a factor of more than 300; with Pythia-160M on MATH from 0.27% to 57%; with Llama-3-8B-Instruct on MATH from 82.9% at 100 samples to 98.44% at 10,000. The paper fits the curve with an exponentiated power law, in which the logarithm of coverage is a constant times a power of $k$, and reports that it is often close to log-linear but not everywhere: the clearest exception is Llama-3-8B-Instruct on MiniF2F-MATH.

```quote
Across multiple tasks and models, we observe that coverage – the fraction of problems that are solved by any generated sample – scales with the number of samples over four orders of magnitude. Interestingly, the relationship between coverage and the number of samples is often log-linear and can be modelled with an exponentiated power law, suggesting the existence of inference-time scaling laws.
```

## Method

Samples are drawn independently at a positive temperature from the same prompt and the same model in each run, and coverage is computed from 10,000 samples per problem on the first four benchmarks, adopting the unbiased pass@$k$ estimator of Chen et al. (Equation 1 of the paper). GSM8K and MATH are evaluated on random subsets of 128 test problems, MiniF2F-MATH on its 130 test problems and SWE-bench Lite on its issues, with the number of attempts there capped at 250 (Sections 2 and 2.1). The paper's exponentiated power law is fitted to 40 points spaced evenly on a log scale between 0 and 10,000 samples, and the paper reports the fit for Llama-3, Gemma, Pythia and DeepSeek-Coder models (Section 3.1, Appendix C).

## Remarks

- The quantity is measured with an oracle that knows which sample is correct; it is not the success rate of a system that has to choose (Section 2).
- The paper reports that the coverage of the Pythia models stays at zero on CodeContests at every budget up to 10,000 samples, and calls this the exception to the pattern across models (Section 2.2).
- The fitted law is an empirical fit and the paper says so: it is less exact than the scaling laws of training, and the deviations are visible on MiniF2F-MATH (Section 3.1).
- The models are used as released, without training or fine-tuning for the tasks; the paper uses a positive sampling temperature as the only way of making the samples differ (Section 5).

---
type: open-problem
summary: "Can we bound the effect of substituting a sparse reconstruction on rare model behaviors that contribute little to average reconstruction loss?"
home: "[[Open problems]]"
prerequisites: ["[[Sparse autoencoders]]", "[[Evaluating sparse autoencoders]]"]
status: open
review: draft
---

> [!open]
> For a sparse autoencoder trained on the activations of a language model, can we bound the change in the model's behavior when its activations are replaced by the reconstruction, on the rare behaviors that contribute little to the average reconstruction loss?

## The question

No paper states this question, and no source states a conjecture that answers it, so this page states none. What is missing for a precise statement is fourfold.

First, "rare model behaviors" names no class. The closest the cited work comes to a definition is a statement about frequency: in Claude 3 Sonnet's autoencoders, the frequency at which a concept becomes more than half likely to have its own feature is slightly below the inverse of the number of alive features ([[The dictionary size at which a sparse autoencoder finds a concept tracks the frequency of the concept]]); as this page reads it, a behavior whose concept is rare in the training text is the kind of behavior the average reconstruction loss under-weights, but no source says so. No source defines a rare behavior as one below a frequency threshold, or as one whose substitution effect is large relative to its share of the loss, and a precise question would fix one of these.

Second, "contribute little to average reconstruction loss" needs a measure of both sides. The reconstruction loss of [[Sparse autoencoders]] is the mean squared error over the training activations, and the substitution effect is a change in the model's next-token predictions, measured as a Kullback-Leibler divergence or a cross-entropy difference ([[gao2024scaling]]). gao2024scaling relates the two per layer and per token position — the downstream loss and KL get strictly worse with layer even where the normalized MSE drops, and the first token positions have worse downstream loss and KL despite better normalized MSE (Appendix F) — and finds the relation loose there; no source gives a bound on a subset of inputs: the average reconstruction error and the average downstream change are related by a power law at a fixed sparsity ([[Substituting a sparse reconstruction leaves the average downstream loss of a language model nearly unchanged]]), but nothing bounds the change on a subset of inputs by the reconstruction error on that subset.

Third, "bound the effect" could mean a bound in either direction. A bound that holds for every reconstruction of a given error would be an upper bound on the causal cost; the results below show that the cost of the reconstruction error can be large — removing the residual stream error nodes severely disrupts the model ([[Removing the reconstruction residual of a sparse autoencoder disrupts the model's behavior]]) — so a useful bound would have to say what property of the behavior — its frequency, its size in activation space, its dependence on the reconstructed latents — controls it. None of the cited sources states such a property.

Fourth, the substitution itself is not uniquely defined. Replacing the residual stream by the reconstruction is one intervention; replacing it by the reconstruction plus the error term, as sparse feature circuits do, is another, and the two differ exactly in whether the error term is kept ([[marks2024sparse]]). A precise question would say which intervention it means and on which layer.

## What is known

The results below each hold in one setting, and the settings differ in model, layer and measure. None of them bounds the change in a rare behavior. What they establish is that the average downstream change tracks the average reconstruction error (imperfectly), that the reconstruction error itself can carry a large causal effect, and that the metrics meant to detect such gaps are noisy; whether that is all the question needs is this page's reading, not a claim of any source.

The average effect tracks the average error, and imperfectly. For $k$-sparse autoencoders on GPT-2 small and the GPT-4 family, the mean squared reconstruction error and the downstream Kullback-Leibler divergence and delta cross-entropy follow a clean power law at a fixed sparsity, but the relation breaks when the sparsity is modulated at test time, and the zero-ablation baseline is so high that even a poor reconstruction scores high on the fraction of loss recovered:

![[Substituting a sparse reconstruction leaves the average downstream loss of a language model nearly unchanged]]

The reconstruction error is itself causally relevant. In sparse feature circuits on Pythia-70M and Gemma-2-2B, the error terms — the part of an activation the autoencoder does not reconstruct — are nodes of the computation graph, and removing the residual stream error nodes severely disrupts the model and curtails its maximum performance:

![[Removing the reconstruction residual of a sparse autoencoder disrupts the model's behavior]]

As this page reads it, this is the closest result to the question: it says the error term matters for the model's behavior, not how much of the behavior it accounts for on a rare subset of inputs.

Training on the downstream effect rather than the reconstruction changes the picture. An autoencoder trained end-to-end on the Kullback-Leibler divergence between the original model's output and the output of the model with the reconstruction inserted explains more network performance with more than twice as few features per datapoint as a locally trained one, on GPT2-small and Tinystories-1M, while having worse reconstruction mean squared error at each layer:

![[An end-to-end trained sparse autoencoder explains more performance with fewer features than a locally trained one]]

The paper states the claim this page builds on: the importance of a feature as measured by its effect on the mean squared error may not strongly correlate with how important the feature is for explaining the network's performance ([[braun2024identifying]]).

The measurements that would detect a gap are unreliable. An audit of the SAEBench metrics finds that targeted probe perturbation and spurious correlation removal fail multiple reliability lenses at their canonical settings and should not be used, and that every other metric is noisier and less discriminative than assumed: under reseeding, the coefficient of variation of spurious correlation removal is 3–6% and of targeted probe perturbation 16–39%, and for a panel of four Matryoshka variants only the core reconstruction metrics, the sae-probes variant of sparse probing and RAVEL disentangle carry a signal distinguishable from chance:

![[Two SAEBench metrics fail reliability audits and the rest are noisier than assumed]]

What none of these results gives is a bound of any kind on the change in behavior on a rare subset of inputs. The power law of the first result is an average over all evaluated tokens; the ablation of the second is a removal, not a substitution bound; the end-to-end result compares two training objectives, not two bounds; and the audit is about the reliability of the metrics, not about the reconstruction error. Whether the effect of a substitution can be bounded by a quantity computable from the reconstruction error and the frequency of the behavior is, as this page reads the four papers, not tested by any of them.

## What a solution would have to show

A solution would state, for a fixed autoencoder and a fixed intervention, a bound on the change in the model's behavior — in the Kullback-Leibler divergence or the cross-entropy difference on a subset of inputs — in terms of quantities computable before the intervention: the reconstruction error on that subset, the frequency of the behavior in the training distribution, and a property of the latents the behavior depends on. The bound would have to be non-vacuous in the regime the question names: for a subset of inputs whose contribution to the average reconstruction loss is small, it would have to allow the change in behavior on that subset to be large, or to prove that it cannot.

The results above leave out three things a solution would have to address, as this page reads them. The distribution of the substitution effect over inputs: every cited result measures an average over a corpus, and no source reports how the downstream change is spread over tokens or behaviors, so the first step is a measurement of that spread. The layer and the intervention: each cited result is stated at the fixed layers of the models it studies — the residual stream of GPT-2 small at layer 8 and of the GPT-4 family five-sixths of the way in ([[gao2024scaling]]), the sublayers of Pythia-70M and Gemma-2-2B ([[marks2024sparse]]), layer 6 of GPT2-small with runs at layers 2, 6 and 10 and on Tinystories-1M ([[braun2024identifying]]) — and a bound would have to say on which layer and for which intervention it holds. And the reliability of the measurement: the audit above shows that the downstream metrics available today carry enough noise that a bound verified on them would need the multi-seed averaging the audit calls for.

## Approaches tried

**Measuring the downstream effect of the substitution.** [[gao2024scaling]] substitute the reconstruction for the residual stream during the forward pass and measure the change in the model's predictions, finding the power-law relation above and proposing the fraction of pretraining compute as an absolute measure instead of the fraction of loss recovered (Section 4.1). The paper relates the average downstream loss to the average reconstruction error and reports no per-input or per-behavior decomposition; its limitations section says raw loss numbers are difficult to interpret and that much more could be done to understand what metrics best track relevance to downstream applications (Section 6). As this page reads it, that is where the measured evidence stops for the question here.

**Tracing the error term through the computation.** [[marks2024sparse]] keep the error term as a node of the computation graph and measure its indirect effect on the model's output, finding that the residual stream error nodes are causally relevant (Sections 2 and 3.2). The paper measures the disruption of removing the error nodes, not the change caused by substituting the reconstruction on a subset of inputs, and says that SAE error nodes are high-dimensional and coarse-grained and cannot be fairly compared to neurons. As this page reads it, that is where the measured evidence stops for the question here.

**Changing the training objective.** [[braun2024identifying]] train the autoencoder on the downstream Kullback-Leibler divergence instead of the reconstruction error, and find the Pareto improvement above (Sections 1 and 3.1). The paper reports the explained performance only as an average over the evaluation set, not distributed over tokens or behaviors, and it names the risk that the reconstruction takes a different computational pathway through the network, which its downstream-reconstruction variant addresses by keeping the activations at later layers close to the original ones (Section 1). As this page reads it, that is where the measured evidence stops for the question here.

**Auditing the metrics.** [[chanin2026benchmarks]] audit the six SAEBench metrics by reseed noise, ground-truth correlation on synthetic autoencoders, and discriminability across training (Sections 3 to 5). Two of the metrics fail at their canonical settings and the rest are noisier than assumed; the audit's discussion lists three directions for the suite beyond the sae-probes design choices — more and more varied datasets per metric, more reliable internal probing steps, and reproducible latent selections that transfer across training runs (Section 7) — and does not evaluate whether the reconstruction error is the right target for rare behaviors. As this page reads it, that is where the measured evidence stops for the question here.
---
type: result
summary: The automated interpretability score often struggles to differentiate between sparse-autoencoder architectures, as reported by the work SAEBench cites; SAEBench itself finds the ReLU architecture worst on loss recovered.
rigor: empirical
provenance: published
source: "[[karvonen2025saebench]]"
locator: "Sections 2.2 and Appendix C.1"
assumes: []
unreported: [data, target, architecture, initialization, objective, algorithm, regime]
architectures: ["[[Transformers]]"]
about: ["[[Automated interpretability]]", "[[Evaluating sparse autoencoders]]"]
review: draft
---

The automated interpretability score, which has a language model write a description of a sparse-autoencoder latent from the sequences that activate it and then use the description to predict which held-out sequences activate the latent, does not separate sparse-autoencoder architectures well. SAEBench reports that the score often struggles to differentiate between architectures, as the work it cites found, and that the Anthropic Interpretability Team found most SAE variants perform comparably while outperforming the standard ReLU SAE; SAEBench itself reports that the ReLU architecture performs worst on loss recovered.

```quote
Automated interpretability using language models has been widely adopted (Paulo et al., 2024; Rajamanoharan et al., 2024b), though it often struggles to differentiate between architectures (Anthropic Interpretability Team, 2024b).

[...]

While metrics like automated-interpretability attempt to quantify feature interpretability, they may not reflect the nuanced insights gained through manual investigation of SAE latents during mechanistic analysis.
```

## Method

The score is the one of [[Automated interpretability score]]: for each of 1,000 non-dead latents, a language model (gpt-4o-mini) writes a feature description from activating examples sampled from The Pile, and a second LLM judge, given the description, predicts which of a test set of sequences — top-activating, importance-weighted and random — activate the latent; the score is the accuracy of those predictions. The claim is about the score as a measure, and the passages the note quotes are the benchmark's own report of what the work it cites found: that the method "often struggles to differentiate between architectures" and that the Anthropic Interpretability Team found most SAE variants perform comparably while outperforming the standard ReLU SAE. The benchmark's own architecture comparisons, on the Gemma-2-2B and Pythia-160M suites at widths of 4k, 16k and 65k latents, are on the other metrics: it reports that all other architectures outperform the ReLU SAE on absorption, SCR, RAVEL and TPP, that the ReLU SAE performs worst on loss recovered, and that 65k-width ReLU SAEs at $L_0 > 200$ are best on 1-sparse probing.

## Remarks

- The claim that the score "often struggles to differentiate between architectures" is the benchmark's own statement about the measure, reported from the work it cites (the Anthropic Interpretability Team and Rajamanoharan et al.); the paper does not run its own architecture comparison on this score.
- The result is about the score as a measure of architecture quality, not about the descriptions themselves; the paper also says that quantitative metrics may not capture qualitative aspects of interpretability.
- The evidence is the benchmark's report of other work's results, not a measurement the benchmark ran on the automated interpretability score itself.

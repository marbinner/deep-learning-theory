---
type: result
summary: "Pythia 160m and 2.8b checkpoints continued on streams where injected sequences repeat uniformly memorize longer spans of them later, and the trend holds for shuffled content too, though less."
rigor: empirical
provenance: published
source: "[[huang2024demystifying]]"
locator: "Section 4.3, Figure 3; Section 4.4; Appendix C.1, Figure 9"
assumes: ["[[Sequences injected at uniform repetition frequency]]", "[[Next-token prediction on text]]", "[[Continued pretraining with a constant learning rate and a small batch]]"]
unreported: [initialization]
shows: ["[[Memorization of training data]]"]
quantity: []
uses: []
models: []
architectures: ["[[Transformers]]"]
review: draft
---

Continue pretraining a Pythia checkpoint on a stream in which injected sequences are repeated uniformly from a random offset ([[Sequences injected at uniform repetition frequency]]), and measure the verbatim memorization length of the injected sequences: the longest prefix the model reproduces exactly from a prompt prefix. Later checkpoints memorize longer spans, at fixed injection frequency: a checkpoint trained further toward lower perplexity reproduces more of a sequence it has seen at that frequency. The trend is reported for the in-domain sequences at the 1-in-50K frequency of Figure 3; for the shuffled sequences, which are memorized less, Section 4.4 reports that the trend that later checkpoints memorize longer sequences is still seen, with the exception of the 2.8b-10K checkpoint, where original and shuffled sequences are memorized alike. The measurement is at two injection frequencies (every 50K and 10K examples) on three checkpoints each (1K, 10K and 80K steps) of the Pythia 160m and 2.8b models; the source reports no error bars on these figures.

```quote
The findings are clear: later checkpoints memorize more, and the larger model is able to memorize more, even when seeing the sequences fewer times. Overall, checkpoints corresponding to higher quality models are more likely to memorize the injected sequences.
```

## Method

The models are Pythia 160m and 2.8b checkpoints at 1K, 10K and 80K steps, continued on a stream where each injected sequence recurs every 50K or 10K examples, packed 4–10 sequences per run so that the injected sequences are less than 0.04% of the training data (Section 4.3). Figure 3 shows the 1-in-50K runs; the 10K runs are Figure 9 of Appendix C.1, and the shuffled sequences are the dashed lines of Figure 3 (Section 4.4). Verbatim memorization length is measured as the longest exact-match prefix over prompts of 8, 16, 32 and 64 tokens extracted from the injected sequence, greedy-decoded for 64 tokens (Section 3, Appendix A.1). The continued runs use a window of 256 tokens, a batch size of 128 (160m) or 40 (2.8b), and a constant learning rate taken from the 80K checkpoint schedule, with the optimizer state initialized by pretraining on 1M examples (Appendix B.5). The 2.8b models are measured after 20 occurrences and the 160m models after 40, since the 2.8b model already memorizes longer spans at 20 occurrences.

## Remarks

- The result holds the repetition interval uniform: the source varies the frequency of the repetitions but never the evenness of the schedule, so it says nothing about blocked or irregular spacing.
- Memorization length is not extractability from a single prompt: the measure takes the longest match over many prompts, and the source's own stress tests show that a memorized continuation can be recovered from perturbed prefixes ([[huang2024demystifying]], Section 5.2).
- The source reports the optimizer and its schedule for the continued runs (Appendix B.5, quoted in the Method section above), but not the initialization of the checkpoints beyond their step count.
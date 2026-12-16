---
type: result
summary: "At an equal number of training tokens, continued pretraining on data selected by distribution matching over The Pile reaches an 83.76 average F1 over 8 downstream datasets, above manual curation (83.46) and random selection (82.58)."
rigor: empirical
provenance: published
source: "[[xie2023data]]"
locator: "Section 5 and Table 1"
assumes: ["[[The Pile]]", "[[RoBERTa]]"]
architectures: ["[[Transformers]]"]
unreported: ["initialization", "target", "objective", "algorithm", "regime"]
about: ["[[Data pruning and scaling laws]]"]
review: draft
---

For continued pretraining of a [[RoBERTa]]-base language model on 8 downstream datasets from 4 domains, selecting the pretraining data from [[The Pile]] by distribution matching in hashed n-gram features reaches a higher average downstream F1 than manual curation and random selection at the same training budget: with 25M selected examples, a fixed token length of 256, and an equal number of training tokens for every method, DSIR reaches 83.76 average F1 over the 8 datasets, above the 83.46 of manual curation, the 82.88 of heuristic classification and the 82.58 of random selection, with results averaged over 5 seeds ([[xie2023data]], Section 5 and Table 1). The selection is done once, before training, and the comparison holds the training compute fixed; the paper measures the downstream accuracy of one model size and does not measure how the error scales with the number of selected examples.

```quote
We perform a controlled comparison by equalizing the amount of LM training compute for all methods, measured by the number of tokens processed during training, following the compute budget in Gururangan et al. (2020). For random selection, heuristic classification, and DSIR using n-gram features (defined in Section 4), we control the number of selected examples (25M examples with fixed token length 256) and the training protocol.
[...]
Random selection, heuristic classification, and DSIR train on 25M selected examples from The Pile. Heuristic classification and DSIR create a different pretraining dataset for every downstream dataset. All models (including DAPT (Gururangan et al., 2020)) use the same amount of training compute and results are averaged over 5 seeds, with standard deviations in subscripts.
```

## Method

The source selects data for each of the 8 downstream distributions from The Pile with DSIR (importance resampling with hashed n-gram features), continued-pretrains a RoBERTa-base model from the published checkpoint on 25M selected examples with a fixed token length of 256, and fine-tunes and evaluates on each downstream dataset following the protocol of Gururangan et al. (2020), averaging over 5 seeds (Section 5, Appendix H). The compute comparison equalizes the number of training tokens across random selection, heuristic classification and DSIR; the selection cost itself is not part of that accounting.

## Remarks

- The comparison is at one model size and one corpus, and measures accuracy at a fixed number of training tokens, not the exponent of a learning curve: it says nothing about how the F1 scales with the number of selected examples.
- The target distribution for each downstream dataset is that dataset's own unlabeled inputs, so the selection and the evaluation share a domain; the paper reports that pretraining data selected for one target transfers better within its domain than across domains (Section 6).
- The F1 of manual curation comes from the domain-adaptive pretraining checkpoints of Gururangan et al. (2020), whose pretraining corpora were only partly public: the source downloads the public versions as an approximation (Section 6), and in particular replaces the internal S2ORC that Gururangan et al. used for CS papers and Biomed with the public S2ORC (Appendix I).
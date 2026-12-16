---
type: paper
title: "Explicitly Encoding Structural Symmetry is Key to Length Generalization in Arithmetic Tasks"
authors: [Mahdi Sabbaghi, George Pappas, Hamed Hassani, Surbhi Goel]
year: 2024
venue: arXiv preprint
arxiv: "2406.01895"
summary: A transformer trained on numbers with at most 5 digits generalizes to 50-digit addition and multiplication with relative and uniform positional encodings, while absolute encodings fail even with augmentation.
review: draft
---

## What it shows

- Trains a BERT-based encoder-only transformer on addition and multiplication of numbers with at most 5 digits, and reports that with relative position encoding (RPE) it generalizes to numbers with up to 50 digits without additional data for longer sequences, and with a uniform positional encoding (UPE) that assigns each digit of a number the same encoding, plus RPE, it generalizes from multiplying a 3-digit number by a 5-digit number to one by a 20-digit number (Section 3.1, finding F1).
- Reports that traditional absolute positional encodings (APE) fail to generalize to longer sequences even when trained with augmented data that shifts the numbers to capture task symmetries: the in-distribution accuracy on shifted data is near-perfect, above 0.999, but generalization fails (Section 3.1, findings A1 and A3, F2).
- Proves on a simplified linear seq-to-seq regression task that captures the digit alignment of addition, trained with gradient descent and infinitesimal weight decay on the positional vectors in the population regime, that APE learns nothing on the padded positions and fails, that APE with augmentation learns spurious correlations between distant positions and fails, and that RPE yields the adjacency structure and generalizes (Proposition 5.1, informal, proved in Appendix D).
- Reports that covering higher-complexity shorter sequences — carry chains in the tails of the training distribution — improves generalization to longer sequences, and that for addition 5-digit numbers already cover enough of them to generalize to 50 digits (finding F3).

## Limits

The positive results are for encoder-only models on arithmetic with a fixed-width digit format in which numbers are left-padded, chosen so that the relative coordinates of digits are consistent; the paper notes that causal settings need additional tricks such as reversing digits. The theoretical result is for a one-layer linear model in a population regime on a simplified task, not for the trained transformers of the experiments. The experiments train on numbers of at most 5 digits and test up to 50, on synthetic arithmetic tasks; nothing is measured on natural text, and the multiplication result is for one operand fixed at 3 digits.
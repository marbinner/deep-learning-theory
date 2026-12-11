---
type: paper
title: "Maintaining Plasticity in Deep Continual Learning"
authors: ["Shibhansh Dohare", "J. Fernando Hernandez-Garcia", "Parash Rahman", "A. Rupam Mahmood", "Richard S. Sutton"]
year: 2023
venue: "arXiv preprint (published in Nature 632, 768–774 (2024) as 'Loss of plasticity in deep continual learning', with six authors)"
arxiv: "2306.13812"
summary: "Shows that backpropagation trained through a long sequence of tasks loses the ability to learn the later ones, names three changes that accompany the loss, and proposes continual backpropagation."
review: draft
---

## What it shows

- **Loss of plasticity on a long task sequence.** A convolutional network trained by stochastic gradient descent with momentum through 2000 binary classification tasks built from ImageNet falls from about 89% accuracy on early tasks to about 77% on the 2000th, near a linear baseline (Section 2, Figure 1).
- **Generality.** A feed-forward network trained online through 800 permuted MNIST tasks loses accuracy across tasks for a range of step sizes, widths and rates of task change (Section 3, Figure 2), and networks with six activation functions lose it on a slowly changing regression task (Appendix B, Figure 10).
- **Three accompanying changes.** In online permuted MNIST the loss of accuracy comes with more constant units, a larger average weight magnitude and a lower effective rank of the representation (Section 4, Figure 3).
- **Existing methods.** $L^2$ regularization and shrink-and-perturb ease the loss, while Adam, dropout and online normalization worsen it, and none removes it (Section 5, Figure 4).
- **Continual backpropagation.** Reinitializing a small fraction of the least useful hidden units at every step, beside the gradient step, keeps the accuracy from falling on the two classification problems and the error from rising on the regression one (Section 6, Figures 6 and 7, and Appendix B, Figure 10).

## Limits

- Every experiment is a supervised learning problem constructed from a dataset, and the one reinforcement learning experiment (Appendix C) is called preliminary by the authors, with no full parameter sweep.
- The paper reports that loss of plasticity is correlated with the three quantities of Section 4 and says that each "partially explains" it; it does not show that any of them causes it, and it says that which properties of the initial distribution matter "remains unclear" (Section 7).
- The utility measure of continual backpropagation is described by the authors as a heuristic (Section 6).
- The work appeared in *Nature* **632**, 768–774 (2024), online on 21 August 2024, under the title "Loss of plasticity in deep continual learning" and with six authors, Qingfeng Lan the third (https://www.nature.com/articles/s41586-024-07711-7). This note records the arXiv version, which has five authors and the title above; the statements that cite it quote the arXiv text, and the published version differs in its title, its author list, its figures and some of its numbers (its main text gives 88% on the early tasks where the arXiv version gives 89%).

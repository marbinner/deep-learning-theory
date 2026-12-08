---
type: paper
title: "An analytic theory of generalization dynamics and transfer learning in deep linear networks"
authors: [Andrew K. Lampinen, Surya Ganguli]
year: 2019
venue: "International Conference on Learning Representations (ICLR) 2019"
arxiv: "1809.10374"
summary: Combines the exact learning dynamics of deep linear networks with a random matrix analysis of noisy low-rank data to give the training and test error as a function of training time.
review: draft
---

## What it shows

- Sets up a student-teacher problem in which a low-rank linear teacher with a few singular values generates noisy labels, and the student is a deep linear network trained on whitened inputs (Section 2).
- For a training-aligned student, whose singular vectors already equal those of the training data, the singular values follow the exact sigmoid of the earlier exact solutions, and the modes are picked up from the largest training-data singular value downwards (Section 3.1, Eq. (9)).
- In the limit of large input and output dimension with a fixed aspect ratio, relates the singular modes of the noisy training data to those of the teacher, with a phase transition below which a teacher mode is not visible in the data at all (Section 3.2, Eqs. (11) to (13)).
- Gives closed expressions for the training and test error as a function of time, network size, initialization norm and task structure (Section 3.3, Eqs. (14) and (15)).
- The theory implies that test error first falls as the signal modes are learned and then rises as the learning wave enters the bulk of the noise, so that early stopping is optimal, and it explains why randomized labels are learned more slowly than structured data (Sections 3.4 and 3.5).
- Extends the theory to deeper students and to several tasks, where the transfer benefit depends on the signal-to-noise ratios and on the alignment of the input feature subspaces of the tasks (Section 4).

## Limits

The closed forms are asymptotic, in the limit of large input and output dimension with a fixed ratio and a teacher of finite rank; for deeper students the learning time as a function of the mode strength is left as an integral that is inverted numerically. The training-aligned student has the singular vectors of the data already, and randomly initialized students lag behind it, with a lag that grows with depth. Many of the phenomena are reproduced qualitatively but not quantitatively in nonlinear networks.

---
type: paper
title: "A Comprehensive Review on Solving the System of Equations AX = C and XB = D"
authors: [Qing-Wen Wang, Zi-Han Gao, Jia-Le Gao]
year: 2025
venue: "Symmetry 17(4), 625"
doi: "10.3390/sym17040625"
summary: "Surveys when one matrix solves two linear matrix equations, one from the left and one from the right, and gives the solutions with generalized inverses, starting from Penrose's criterion."
review: draft
---

## What it shows

- **Theorem 1**, which the paper attributes to Penrose. For complex matrices $A$, $C$, $E$ and $F$ of fitting sizes there is a matrix $Z$ with $AZ=C$ and $ZE=F$ if and only if each of the two equations has a solution and $AF=CE$. With the Moore–Penrose pseudoinverses $A^{+}$ and $E^{+}$ the condition reads $AA^{+}C=C$, $FE^{+}E=F$ and $AF=CE$. A solution is then $Z=A^{+}C+FE^{+}-A^{+}AFE^{+}$.
- **Theorem 2** has the same criterion for any generalized inverses $P$ of $A$ and $Q$ of $E$, that is, matrices with $APA=A$ and $EQE=E$. All solutions are $Z=PC+FQ-PAFQ+(I-PA)Y(I-EQ)$ with an arbitrary matrix $Y$.
- The rest of the survey lists solutions with further properties, such as Hermitian, positive semidefinite, orthogonal or least-squares solutions, and the same system over Hilbert spaces, rings and quaternions.

## Limits

- Theorem 1 calls its formula the general solution. It is one solution: the term with the arbitrary matrix $Y$ appears only in Theorem 2.
- The paper is a survey, and Theorems 1 and 2 are stated there without proof.
- What is said here was read in the published version: Section 1 and Section 2 up to Theorem 4. The paper of Penrose of 1955 was not read.

> [!notation]
> - $A$, $C$, $E$, $F$ — the given matrices; the paper writes `A`, `C`, `B` and `D`.
> - $Z$ — the matrix that is looked for; the paper writes `X`.
> - $P$, $Q$ — generalized inverses of $A$ and of $E$.
> - $Y$ — an arbitrary matrix of the size of $Z$.

// setup

struct Zero;
struct One;

trait U64Value {
    const VALUE: u64;
}

trait Num {
    type Succ: Num;
}

trait Add<Rhs> {
    type Output;
}

/// your solution goes here:
mod solution {
    use super::*;

    impl U64Value for Zero {
        const VALUE: u64 = 0;
    }

    impl U64Value for One {
        const VALUE: u64 = 1;
    }

    impl<Lhs: U64Value, Rhs: U64Value> U64Value for (Lhs, Rhs) {
        const VALUE: u64 = Lhs::VALUE * 2 + Rhs::VALUE;
    }

    impl Num for Zero {
        type Succ = One;
    }

    impl Num for One {
        type Succ = (One, Zero);
    }

    impl<Lhs: Num> Num for (Lhs, Zero) {
        type Succ = (Lhs, One);
    }

    impl<Lhs: Num> Num for (Lhs, One) {
        type Succ = (Lhs::Succ, Zero);
    }

    impl<N: Num> Add<Zero> for N {
        type Output = N;
    }

    impl<N: Num> Add<One> for N {
        type Output = N::Succ;
    }

    impl<H1: Add<H2>, H2> Add<(H2, Zero)> for (H1, Zero) {
        type Output = (<H1 as Add<H2>>::Output, Zero);
    }

    impl<H1: Add<H2>, H2> Add<(H2, Zero)> for (H1, One) {
        type Output = (<H1 as Add<H2>>::Output, One);
    }
    impl<H1: Add<H2>, H2> Add<(H2, One)> for (H1, Zero) {
        type Output = (<H1 as Add<H2>>::Output, One);
    }
    impl<H1: Add<H2>, H2> Add<(H2, One)> for (H1, One)
    where
        <H1 as Add<H2>>::Output: Num,
    {
        type Output = (<<H1 as Add<H2>>::Output as Add<One>>::Output, Zero);
    }

    impl<H1, L1> Add<(H1, L1)> for (One)
    where
        (H1, L1): Num,
    {
        type Output = <(H1, L1) as Num>::Succ;
    }

    impl<H1, L1> Add<(H1, L1)> for (Zero)
    where
        (H1, L1): Num,
    {
        type Output = (H1, L1);
    }
}

#[cfg(test)]
mod tests {
    use std::marker::PhantomData;

    use super::*;

    type Two = (One, Zero);
    type Three = (One, One);

    type Four = ((One, Zero), Zero);
    type Five = ((One, Zero), One);
    type Six = ((One, One), Zero);
    type Seven = ((One, One), One);

    type Eight = (((One, Zero), Zero), Zero);
    type Nine = (((One, Zero), Zero), One);
    type Ten = (((One, Zero), One), Zero);

    /// type equality helper
    struct EqTypes<T, U>(PhantomData<(T, U)>);
    impl<T> EqTypes<T, T> {
        fn assert() {}
    }

    /// test 1
    #[test]
    fn test_u64() {
        const _: () = assert!(Zero::VALUE == 0);
        const _: () = assert!(One::VALUE == 1);
        const _: () = assert!(Two::VALUE == 2);
        const _: () = assert!(Three::VALUE == 3);
        const _: () = assert!(Four::VALUE == 4);
        const _: () = assert!(Five::VALUE == 5);
        const _: () = assert!(Six::VALUE == 6);
        const _: () = assert!(Seven::VALUE == 7);
        const _: () = assert!(Eight::VALUE == 8);
        const _: () = assert!(Nine::VALUE == 9);
        const _: () = assert!(Ten::VALUE == 10);
    }

    /// test 2
    #[test]
    fn test_succ() {
        macro_rules! assert_succ {
            ($t1:ty => $t2:ty) => {
                EqTypes::<<$t1 as Num>::Succ, $t2>::assert();
            };
        }

        assert_succ!(Zero => One);
        assert_succ!(One => Two);
        assert_succ!(Two => Three);
        assert_succ!(Three => Four);
        assert_succ!(Four => Five);
        assert_succ!(Five => Six);
        assert_succ!(Six => Seven);
        assert_succ!(Seven => Eight);
        assert_succ!(Eight => Nine);
        assert_succ!(Nine => Ten);
    }

    /// test 3
    #[test]
    fn test_add() {
        type Sum<A, B> = <A as Add<B>>::Output;

        macro_rules! assert_sum {
            ($t1:ident + $t2:ident = $t3:ident) => {
                EqTypes::<Sum<$t1, $t2>, $t3>::assert();
                EqTypes::<Sum<$t2, $t1>, $t3>::assert();
            };
        }

        assert_sum!(Zero + Zero = Zero);
        assert_sum!(Zero + One = One);
        assert_sum!(Zero + Two = Two);
        assert_sum!(Zero + Three = Three);
        assert_sum!(Zero + Four = Four);
        assert_sum!(Zero + Five = Five);
        assert_sum!(Zero + Six = Six);
        assert_sum!(Zero + Seven = Seven);
        assert_sum!(Zero + Eight = Eight);
        assert_sum!(Zero + Nine = Nine);
        assert_sum!(Zero + Ten = Ten);

        assert_sum!(One + One = Two);
        assert_sum!(One + Two = Three);
        assert_sum!(One + Three = Four);
        assert_sum!(One + Four = Five);
        assert_sum!(One + Five = Six);
        assert_sum!(One + Six = Seven);
        assert_sum!(One + Seven = Eight);
        assert_sum!(One + Eight = Nine);
        assert_sum!(One + Nine = Ten);

        assert_sum!(Two + Two = Four);
        assert_sum!(Two + Three = Five);
        assert_sum!(Two + Four = Six);
        assert_sum!(Two + Five = Seven);
        assert_sum!(Two + Six = Eight);
        assert_sum!(Two + Seven = Nine);
        assert_sum!(Two + Eight = Ten);

        assert_sum!(Three + Three = Six);
        assert_sum!(Three + Four = Seven);
        assert_sum!(Three + Five = Eight);
        assert_sum!(Three + Six = Nine);
        assert_sum!(Three + Seven = Ten);

        assert_sum!(Four + Four = Eight);
        assert_sum!(Four + Five = Nine);
        assert_sum!(Four + Six = Ten);

        assert_sum!(Five + Five = Ten);
    }
}

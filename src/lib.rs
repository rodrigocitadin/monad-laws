#[cfg(test)]
mod monad_laws {
    use std::fmt::Debug;

    // -------------------------
    // OPTION
    // -------------------------

    fn f_opt(x: i32) -> Option<i32> {
        if x % 2 == 0 { Some(x + 1) } else { None }
    }

    fn g_opt(y: i32) -> Option<i32> {
        if y >= 10 { Some(y * 2) } else { None }
    }

    #[test]
    fn option_left_identity() {
        let x = 4;
        let left = Some(x).and_then(f_opt);
        let right = f_opt(x);
        assert_eq!(left, right);

        let x2 = 3;
        let left2 = Some(x2).and_then(f_opt);
        let right2 = f_opt(x2);
        assert_eq!(left2, right2);
    }

    #[test]
    fn option_right_identity() {
        let m1 = Some(10);
        let m2: Option<i32> = None;

        let left1 = m1.and_then(Some);
        let left2 = m2.and_then(Some);

        assert_eq!(left1, m1);
        assert_eq!(left2, m2);
    }

    #[test]
    fn option_associativity() {
        let m_vals = [Some(4), Some(3), None];

        for m in m_vals {
            let left = m.and_then(f_opt).and_then(g_opt);
            let right = m.and_then(|x| f_opt(x).and_then(g_opt));
            assert_eq!(left, right);
        }
    }

    // -------------------------
    // RESULT
    // -------------------------

    type Err = String;

    fn f_res(x: i32) -> Result<i32, Err> {
        if x >= 0 {
            Ok(x + 1)
        } else {
            Err("negative".into())
        }
    }

    fn g_res(y: i32) -> Result<i32, Err> {
        if y % 3 == 0 {
            Ok(y / 3)
        } else {
            Err("not_divisible_by_3".into())
        }
    }

    #[test]
    fn result_left_identity() {
        let x = 6;
        let left = Ok(x).and_then(f_res);
        let right = f_res(x);
        assert_eq!(left, right);

        let x2 = -1;
        let left2 = Ok(x2).and_then(f_res);
        let right2 = f_res(x2);
        assert_eq!(left2, right2);
    }

    #[test]
    fn result_right_identity() {
        let m_ok: Result<i32, Err> = Ok(9);
        let m_err: Result<i32, Err> = Err("fail".into());

        let left_ok = m_ok.clone().and_then(Ok);
        let left_err = m_err.clone().and_then(Ok);

        assert_eq!(left_ok, m_ok);
        assert_eq!(left_err, m_err);
    }

    #[test]
    fn result_associativity() {
        let cases: [Result<i32, Err>; 3] = [Ok(6), Ok(-2), Err("x".into())];

        for m in cases {
            let left = m.clone().and_then(f_res).and_then(g_res);
            let right = m.and_then(|x| f_res(x).and_then(g_res));
            assert_eq!(left, right);
        }
    }

    // -------------------------------------------------
    // generic versions, showing signatures
    // -------------------------------------------------

    fn law_left_identity_option<T, U, F>(x: T, mut f: F)
    where
        F: FnMut(T) -> Option<U>,
        U: Eq + Debug,
        T: Clone + Eq + Debug,
    {
        let left = Some(x.clone()).and_then(|v| f(v));
        let right = f(x);
        assert_eq!(left, right);
    }

    fn law_right_identity_option<T>(m: Option<T>)
    where
        T: Clone + Eq + Debug,
    {
        let left = m.clone().and_then(Some);
        assert_eq!(left, m);
    }

    fn law_associativity_option<T, U, V, F, G>(m: Option<T>, mut f: F, mut g: G)
    where
        F: FnMut(T) -> Option<U>,
        G: FnMut(U) -> Option<V>,
        V: Eq + Debug,
        T: Clone + Eq + Debug,
    {
        let left = m.clone().and_then(|x| f(x)).and_then(|y| g(y));
        let right = m.and_then(|x| f(x).and_then(|y| g(y)));
        assert_eq!(left, right);
    }

    fn law_left_identity_result<T, U, E, F>(x: T, mut f: F)
    where
        F: FnMut(T) -> Result<U, E>,
        U: Eq + Debug,
        E: Clone + Eq + Debug,
        T: Clone + Eq + Debug,
    {
        let left = Ok(x.clone()).and_then(|v| f(v));
        let right = f(x);
        assert_eq!(left, right);
    }

    fn law_right_identity_result<T, E>(m: Result<T, E>)
    where
        T: Clone + Eq + Debug,
        E: Clone + Eq + Debug,
    {
        let left = m.clone().and_then(Ok);
        assert_eq!(left, m);
    }

    fn law_associativity_result<T, U, V, E, F, G>(m: Result<T, E>, mut f: F, mut g: G)
    where
        F: FnMut(T) -> Result<U, E>,
        G: FnMut(U) -> Result<V, E>,
        V: Eq + Debug,
        T: Clone + Eq + Debug,
        E: Clone + Eq + Debug,
    {
        let left = m.clone().and_then(|x| f(x)).and_then(|y| g(y));
        let right = m.and_then(|x| f(x).and_then(|y| g(y)));
        assert_eq!(left, right);
    }

    #[test]
    fn generic_signatures_compile() {
        law_left_identity_option(4, f_opt);
        law_right_identity_option(Some(10));
        law_associativity_option(Some(4), f_opt, g_opt);

        law_left_identity_result(6, f_res);
        law_right_identity_result::<_, Err>(Ok(9));
        law_associativity_result(Ok(6), f_res, g_res);
    }
}

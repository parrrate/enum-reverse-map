use enum_reverse_map::ReverseMap;

#[test]
fn example() {
    #[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
    enum From {
        Full,
        Partial,
        Empty,
    }

    #[derive(Debug, PartialEq, Eq, PartialOrd, Ord, ReverseMap)]
    #[reverse_map(from = From, all(Full))]
    enum To {
        #[reverse_map(from(Partial))]
        AllButEmpty,
        OnlyFull,
    }

    assert_eq!(From::Full.as_ref(), &[To::AllButEmpty, To::OnlyFull]);
    assert_eq!(From::Partial.as_ref(), &[To::AllButEmpty]);
    assert_eq!(From::Empty.as_ref(), &[]);

    assert_eq!(To::AllButEmpty.as_ref(), &[From::Full, From::Partial]);
    assert_eq!(To::OnlyFull.as_ref(), &[From::Full]);
}

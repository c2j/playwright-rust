use crate::{
    api::element_handle::ElementHandle,
    imp::{
        core::*,
        page::{Page as PageImpl},
        prelude::*
    }
};

/// Coverage gathers information about parts of JavaScript and CSS that were used by the page.
///
/// An example of using JavaScript coverage to produce Istanbul report for page load:
///
/// **NOTE** Coverage APIs are disabled by default. Use
/// [`BrowserType::with_produce_node_coverage()`] to enable them.
#[derive(Debug, Clone)]
pub struct Coverage {
    inner: Weak<PageImpl>
}

impl Coverage {
    pub(crate) fn new(inner: Weak<PageImpl>) -> Self { Self { inner } }

    /// Returns coverage is started for all scripts on the page.
    ///
    /// **NOTE** Anonymous scripts are ones that don't have an associated url. These are scripts that are dynamically
    /// created on the page, for example via `eval('document.createElement("script")')`.
    pub fn start_js_coverage(&self) -> CoverageBuilder { CoverageBuilder::new(self.inner.clone(), CoverageType::JS) }

    /// Returns coverage is started for all stylesheets on the page.
    ///
    /// Returns [Promise](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Promise) that resolves to the array of coverage reports for all stylesheets.
    ///
    /// **NOTE** CSS Coverage doesn't include dynamically injected style tags without sourceURLs.
    pub fn start_css_coverage(&self) -> CoverageBuilder { CoverageBuilder::new(self.inner.clone(), CoverageType::CSS) }

    /// Stops JavaScript coverage and returns coverage.
    pub async fn stop_js_coverage(&self) -> ArcResult<Vec<JSCoverageEntry>> {
        // TODO: Implement JS coverage stop
        // let page = upgrade(&self.inner)?;
        // page.coverage_stop_js().await
        todo!()
    }

    /// Stops CSS coverage and returns coverage.
    pub async fn stop_css_coverage(&self) -> ArcResult<Vec<CSSCoverageEntry>> {
        // TODO: Implement CSS coverage stop
        // let page = upgrade(&self.inner)?;
        // page.coverage_stop_css().await
        todo!()
    }
}

pub enum CoverageType {
    JS,
    CSS
}

pub struct CoverageBuilder {
    inner: Weak<PageImpl>,
    coverage_type: CoverageType
}

impl CoverageBuilder {
    fn new(inner: Weak<PageImpl>, coverage_type: CoverageType) -> Self {
        Self { inner, coverage_type }
    }

    /// Automatically includes sources of external scripts.
    pub fn include_isomorphic_script_urls(&mut self) -> &mut Self {
        // TODO: Implement isomorphic script URL inclusion
        self
    }

    /// Stops coverage and returns the coverage results.
    pub async fn stop(self) -> ArcResult<Vec<CoverageEntry>> {
        // TODO: Implement coverage stop
        let _ = self.inner;
        todo!()
    }
}

/// Coverage entry for JavaScript scripts.
#[derive(Debug, Clone)]
pub struct JSCoverageEntry {
    /// Script ID.
    pub script_id: String,
    /// Script URL.
    pub url: String,
    /// Whether the script is anonymous.
    pub is_inline: bool,
    /// Script source if inline.
    pub source: Option<String>,
    /// Coverage data.
    pub functions: Vec<FunctionCoverage>,
}

/// Coverage entry for CSS stylesheets.
#[derive(Debug, Clone)]
pub struct CSSCoverageEntry {
    /// Stylesheet URL.
    pub url: String,
    /// Whether the stylesheet is inline.
    pub is_inline: bool,
    /// Stylesheet source if inline.
    pub source: Option<String>,
    /// Coverage data.
    pub ranges: Vec<RangeCoverage>,
}

/// Function coverage data.
#[derive(Debug, Clone)]
pub struct FunctionCoverage {
    /// Function name.
    pub name: String,
    /// Start position in the source.
    pub start: usize,
    /// End position in the source.
    pub end: usize,
    /// Coverage count.
    pub count: usize,
}

/// Coverage range.
#[derive(Debug, Clone)]
pub struct RangeCoverage {
    /// Start position in the source.
    pub start: usize,
    /// End position in the source.
    pub end: usize,
    /// Coverage count.
    pub count: usize,
}

/// Union type for coverage entries.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum CoverageEntry {
    /// JavaScript coverage.
    JS(JSCoverageEntry),
    /// CSS coverage.
    CSS(CSSCoverageEntry),
}

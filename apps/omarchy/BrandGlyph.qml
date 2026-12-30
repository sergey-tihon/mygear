import QtQuick
import QtQuick.Shapes

Shape {
    id: brandGlyph
    property color foregroundColor: "white"
    transform: Scale {
        xScale: Math.min(brandGlyph.width, brandGlyph.height) / 1024
        yScale: Math.min(brandGlyph.width, brandGlyph.height) / 1024
    }

    ShapePath {
        strokeWidth: -1
        fillColor: foregroundColor
        PathSvg { path: "M743 256L737 251L625 186L608 101L416 101L399 186L287 251L204 223L108 390L173 447L173 577L108 634L204 801L287 773L399 838L416 923L608 923L625 838L737 773L820 801L916 634L851 577L857 512L821 473L528 473L528 585L708 585L715 602L692 642L661 677L623 704L581 723L535 733L489 733L443 723L401 704L363 677L332 642L309 602L295 558L290 512L295 466L309 422L332 382L363 347L401 320L443 301L489 291L535 291L581 301L623 320L661 347Z" }
    }
}

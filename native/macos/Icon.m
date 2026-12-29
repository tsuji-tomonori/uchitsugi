// Generate icons at build time using a text glyph from the system font.
#import <Cocoa/Cocoa.h>
int main(int argc, const char **argv) {
    @autoreleasepool {
        if (argc != 2) return 1;
        NSString *folder = [NSString stringWithUTF8String:argv[1]];
        for (NSNumber *base in @[@16, @32, @128, @256, @512]) {
            for (int scale = 1; scale <= 2; ++scale) {
                NSInteger n = base.integerValue * scale;
                NSBitmapImageRep *image = [[NSBitmapImageRep alloc] initWithBitmapDataPlanes:NULL
                    pixelsWide:n pixelsHigh:n bitsPerSample:8 samplesPerPixel:4 hasAlpha:YES
                    isPlanar:NO colorSpaceName:NSDeviceRGBColorSpace bytesPerRow:0 bitsPerPixel:0];
                [NSGraphicsContext saveGraphicsState];
                NSGraphicsContext.currentContext = [NSGraphicsContext graphicsContextWithBitmapImageRep:image];
                [[NSColor colorWithSRGBRed:0.03 green:0.34 blue:0.34 alpha:1] setFill];
                [[NSBezierPath bezierPathWithRoundedRect:NSMakeRect(0,0,n,n)
                     xRadius:n*0.22 yRadius:n*0.22] fill];
                NSFont *font = [NSFont systemFontOfSize:n*0.74 weight:NSFontWeightBold];
                NSDictionary *style = @{NSFontAttributeName:font, NSForegroundColorAttributeName:NSColor.whiteColor};
                NSSize size = [@"打" sizeWithAttributes:style];
                [@"打" drawAtPoint:NSMakePoint((n-size.width)/2,(n-size.height)/2) withAttributes:style];
                [NSGraphicsContext restoreGraphicsState];
                NSString *file = [NSString stringWithFormat:@"icon_%@x%@%@.png",base,base,scale==2?@"@2x":@""];
                if (![[image representationUsingType:NSBitmapImageFileTypePNG properties:@{}]
                       writeToFile:[folder stringByAppendingPathComponent:file] atomically:YES]) return 2;
            }
        }
    }
    return 0;
}

module leds (
    input wire clk,
    input wire resetn,
    input wire enable,
    input wire [15:0] wdata,
    input wire [1:0] wstrb,
    output reg [15:0] LED
);
    always @(posedge clk) begin
        if (!resetn) begin
            LED <= 16'b0;
        end else if (enable) begin
            if (wstrb[0]) LED[7:0] <= wdata[7:0];
            if (wstrb[1]) LED[15:8] <= wdata[15:8];
        end
    end
endmodule

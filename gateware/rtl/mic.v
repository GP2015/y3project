module mic (
    input wire clk,
    input wire resetn,
    input wire enable,
    input wire check_ready,
    output wire [31:0] rdata,
    output reg M_CLK,
    input wire M_DATA,
    output wire M_LRSEL
);
    reg [4:0] clk_counter;
    reg [7:0] sample_count;
    reg [8:0] high_count;
    reg [9:0] level;
    reg ready;

    assign M_LRSEL = 0;

    always @(posedge clk) begin
        if (!resetn) begin
            clk_counter <= 0;
            M_CLK <= 0;
            sample_count <= 0;
            high_count <= 0;
            level <= 0;
            ready <= 0;
        end else begin
            clk_counter <= clk_counter + 1'b1;
            M_CLK <= clk_counter[4];

            if (clk_counter == 5'b11111) begin
                if (sample_count == 8'd255) begin
                    level <= {1'b0, high_count} + M_DATA;
                    high_count <= 0;
                    sample_count <= 0;
                    ready <= 1;
                end else begin
                    high_count   <= high_count + M_DATA;
                    sample_count <= sample_count + 1'b1;
                end
            end

            if (enable && ~check_ready) begin
                ready <= 0;
            end
        end
    end

    assign rdata = enable ? (check_ready ? {31'b0, ready} : {22'b0, level}) : 32'b0;

endmodule
